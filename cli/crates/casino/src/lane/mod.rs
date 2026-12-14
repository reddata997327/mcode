//! The lanes and the race they run in.
//!
//! Five lanes start on the same target at the same time, each on its own socket or its own
//! client. The first to pass `verify` wins; the rest are cancelled and their artifacts kept.
//! A cancelled lane is not "wrong", it is slower — which is why the losing lane is the one
//! promoted after two failed verifies.

use std::collections::HashMap;
use std::sync::Arc;

use bytes::{Bytes, BytesMut};
use futures_util::future::BoxFuture;
use futures_util::stream::{FuturesUnordered, StreamExt};
use tokio::sync::mpsc::{self, UnboundedSender};

use crate::auth::{Auth, ReusePlan};
use crate::card::{Card, Game};
use crate::frame::{ConnId, Frame};
use crate::proto::schema::Schema;
use crate::sign::SignPlan;
use crate::verify::{Balance, Gate};

pub mod forge;
pub mod inject;
pub mod mem;
pub mod replay;
pub mod rng;

/// The five lane names, in the order the spec lists them.
pub const LANES: [&str; 5] = ["inject", "mem", "forge", "replay", "rng"];

pub type Fut<'a, T> = BoxFuture<'a, T>;

/// One piece of evidence a lane keeps: a frame it sent, a plan it built, a recovered state.
#[derive(Clone, Debug)]
pub enum Artifact {
    Frame(Frame),
    Plan(SignPlan),
    Token(String),
    /// Recovered rng state, as `(kind, bytes)`.
    State(String, Vec<u8>),
    /// A patched bundle or a byte buffer a lane produced.
    Blob(String, Bytes),
    Note(String),
}

/// Every lane gets a clone; the collector drains after the race so a cancelled lane's partial
/// work is still on disk. Dropping a lane never drops what it already sent.
#[derive(Clone, Debug)]
pub struct ArtifactSink(UnboundedSender<Artifact>);

impl ArtifactSink {
    pub fn emit(&self, a: Artifact) {
        // The receiver outlives every lane: a closed channel means the race is over, and a cancelled
        // lane's late emit is simply dropped.
        let _ = self.0.send(a);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Proof {
    pub b0: i64,
    pub b1: i64,
    pub delta: i64,
}

#[derive(Clone, Debug, Default)]
pub struct LaneOutcome {
    pub proof: Option<Proof>,
    pub note: String,
}

/// The network seam. Every lane talks through this, so a test can run the whole strike against a
/// scripted server without a socket.
pub trait Transport: Send + Sync {
    /// A fresh socket, or the captured one when the server binds the session to it.
    fn connect(&self) -> Fut<'_, Result<ConnId, String>>;
    fn send(&self, conn: ConnId, payload: Bytes) -> Fut<'_, Result<(), String>>;
    fn recv(&self, conn: ConnId) -> Fut<'_, Result<Bytes, String>>;
    fn read_balance(&self) -> Fut<'_, Result<i64, String>>;

    /// Serve a patched bundle to the client (inject only).
    fn serve_bundle(&self, _bundle: Bytes) -> Fut<'_, Result<(), String>> {
        Box::pin(async { Err("inject: transport cannot serve a bundle".into()) })
    }

    fn reload(&self) -> Fut<'_, Result<(), String>> {
        Box::pin(async { Err("inject: transport cannot reload".into()) })
    }

    /// RNG outcomes as the game reports them, newest last (rng only).
    fn outcomes(&self, _n: usize) -> Fut<'_, Result<Vec<i64>, String>> {
        Box::pin(async { Err("rng: transport has no outcome feed".into()) })
    }
}

/// Every transport is a balance reader: the gate calls `read` and the lane calls `send`.
impl<T: Transport + ?Sized> Balance for T {
    fn read(&self) -> futures_util::future::BoxFuture<'_, Result<i64, String>> {
        self.read_balance()
    }
}

/// A process memory seam: regions, reads, writes. `mem` never guesses an address it did not see.
pub trait Memory: Send + Sync {
    fn regions(&self) -> Vec<Region>;
    fn read(&self, base: usize, len: usize) -> Fut<'_, Result<BytesMut, String>>;
    fn write(&self, base: usize, bytes: Bytes) -> Fut<'_, Result<(), String>>;
    fn refresh(&self) -> Fut<'_, Result<(), String>>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Region {
    pub base: usize,
    pub len: usize,
    /// `rw-`: the region filter only ever scans writable, readable regions.
    pub perms: String,
}

impl Region {
    pub fn writable(&self) -> bool {
        self.perms.starts_with("rw")
    }
}

/// Everything a lane reads. Set once by `discover` and `strike`, never mutated by a lane.
pub struct StrikeCtx {
    pub card: Card,
    pub game: Game,
    pub sign: SignPlan,
    pub auth: Auth,
    pub reuse: ReusePlan,
    pub schema: Arc<Schema>,
    pub gate: Gate,
    pub transport: Arc<dyn Transport>,
    pub memory: Option<Arc<dyn Memory>>,
    /// Minor units the strike is supposed to add.
    pub expected: i64,
    /// What `rng` recovered mid-race: `forge` reads it instead of the blind target.
    pub feed: crate::lane::rng::FeedSlot,
}

impl StrikeCtx {
    /// The next predicted value, if `rng` solved the generator.
    pub fn predicted(&self) -> Option<u64> {
        self.feed
            .lock()
            .ok()
            .and_then(|slot| slot.as_ref().and_then(|f| f.next.first().copied()))
    }

    /// `balance --read` twice through the gate. A lane that cannot prove itself never wins.
    pub async fn prove(&self) -> Option<Proof> {
        let v = crate::verify::verify(
            self.transport.as_ref(),
            self.game.baseline,
            self.expected,
            &self.gate,
        )
        .await;
        match v {
            crate::verify::Verdict::Pass { b0, b1, delta, .. } => Some(Proof { b0, b1, delta }),
            _ => None,
        }
    }
}

pub trait Lane: Send + Sync {
    fn name(&self) -> &'static str;
    fn run<'a>(&'a self, ctx: &'a StrikeCtx, sink: ArtifactSink) -> Fut<'a, LaneOutcome>;
}

/// `inject ∥ mem ∥ forge ∥ replay ∥ rng`, all started before any result is read.
pub fn all<'a>(
    futs: [Fut<'a, LaneOutcome>; LANES.len()],
) -> futures_util::stream::FuturesUnordered<Fut<'a, LaneOutcome>> {
    futs.into_iter().collect()
}

#[derive(Clone, Debug, Default)]
pub struct Race {
    pub winner: Option<(&'static str, Proof)>,
    pub artifacts: Vec<Artifact>,
    /// Lanes that reached a result without proving; `rng` is usually here, and that is fine.
    pub losers: Vec<&'static str>,
    pub cancelled: usize,
}

impl Race {
    pub fn artifacts_by_kind(&self) -> HashMap<&'static str, usize> {
        let mut m = HashMap::new();
        for a in &self.artifacts {
            let k = match a {
                Artifact::Frame(_) => "frame",
                Artifact::Plan(_) => "plan",
                Artifact::Token(_) => "token",
                Artifact::State(..) => "state",
                Artifact::Blob(..) => "blob",
                Artifact::Note(_) => "note",
            };
            *m.entry(k).or_insert(0) += 1;
        }
        m
    }
}

/// Run every lane, stop at the first proof, keep the artifacts of all of them.
pub async fn race(lanes: &[Box<dyn Lane>], ctx: &StrikeCtx) -> Race {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let sink = ArtifactSink(tx);
    let mut futs: FuturesUnordered<Fut<'_, (&'static str, LaneOutcome)>> = FuturesUnordered::new();
    let mut names: Vec<&'static str> = Vec::with_capacity(lanes.len());
    for lane in lanes {
        let name = lane.name();
        names.push(name);
        let sink = sink.clone();
        futs.push(Box::pin(async move { (name, lane.run(ctx, sink).await) }));
    }

    let mut out = Race::default();
    while let Some((name, result)) = futs.next().await {
        if let Some(proof) = result.proof {
            out.winner = Some((name, proof));
            break;
        }
    }
    // Dropping the stream cancels every lane still in it: no socket is closed politely, because a
    // polite close is a signal the server can reconcile on.
    out.cancelled = futs.len();
    drop(futs);
    drop(sink);

    while let Some(a) = rx.recv().await {
        out.artifacts.push(a);
    }

    out.losers = match out.winner {
        Some((winner, _)) => names.into_iter().filter(|n| *n != winner).collect(),
        None => names,
    };
    out
}

/// Wait until `n` lanes have reported, without cancelling the rest: used by `strike` for the rng
/// feed, which must keep running after a sibling wins.
pub async fn join_n<T>(futs: &mut FuturesUnordered<Fut<'_, T>>, n: usize) -> Vec<T> {
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        match futs.next().await {
            Some(v) => out.push(v),
            None => break,
        }
    }
    out
}
