//! The strike: discover, capture, read the proto, probe the signature, then race five lanes.
//!
//! ```text
//! discover ─▶ schema ─▶ sign ─▶ auth ─▶ race(inject ∥ mem ∥ forge ∥ replay ∥ rng) ─▶ verify
//!                                          ▲                                   │
//!                                          └──────── promote loser ────────────┘
//! ```
//!
//! Two failed verifies in a row cancel the strike and restart it with the losing lane promoted,
//! which is the same shape as the rollback restart: the lane that lost is not wrong, it is slower.

use std::sync::{Arc, Mutex};

use crate::auth::{self, Auth, ReusePlan};
use crate::card::{Card, Game, Target};
use crate::discover::{self, Probes};
use crate::error::StrikeError;
use crate::frame::Dir;
use crate::lane::forge::Forge;
use crate::lane::inject::Inject;
use crate::lane::mem::Mem;
use crate::lane::replay::Replay;
use crate::lane::rng::{Feed, FeedSlot, Rng};
use crate::lane::{self, Lane, Memory, Race, StrikeCtx, Transport};
use crate::pipelines::{Rollback, Watch};
use crate::proto::schema::Schema;
use crate::sign::{self, SignPlan};
use crate::verify::{FailStreak, Gate, Verdict};

pub struct StrikeConfig {
    pub game: Game,
    /// Minor units the strike is supposed to add.
    pub expected: i64,
    pub gate: Gate,
    /// Lanes in race order; the default is the five the spec lists.
    pub lanes: Option<Vec<Box<dyn Lane>>>,
}

impl core::fmt::Debug for StrikeConfig {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("StrikeConfig")
            .field("game", &self.game)
            .field("expected", &self.expected)
            .field("gate", &self.gate)
            .field("lanes", &self.lanes.as_ref().map(|l| l.len()))
            .finish()
    }
}

impl core::fmt::Debug for Strike {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Strike")
            .field("verdict", &self.verdict)
            .field("promotion", &self.promotion)
            .field("race", &self.race)
            .field("sign", &self.sign.kind)
            .finish_non_exhaustive()
    }
}

impl Default for StrikeConfig {
    fn default() -> Self {
        Self {
            game: Game::new(100, 0),
            expected: 0,
            gate: Gate::default(),
            lanes: None,
        }
    }
}

pub struct Strike {
    pub card: Card,
    pub schema: Arc<Schema>,
    pub sign: SignPlan,
    pub auth: Auth,
    pub reuse: ReusePlan,
    pub race: Race,
    pub verdict: Verdict,
    /// Which restart this was: 0 is the first strike.
    pub promotion: u8,
    pub feed: FeedSlot,
    pub transport: Arc<dyn Transport>,
}

pub fn default_lanes() -> Vec<Box<dyn Lane>> {
    vec![
        Box::new(Inject),
        Box::new(Mem),
        Box::new(Forge),
        Box::new(Replay),
        Box::new(Rng),
    ]
}

/// Everything before the race: the card, the schema, the sign plan and the auth plan.
pub async fn prepare(
    target: &Target,
    probes: &dyn Probes,
) -> (Card, Schema, SignPlan, Auth, ReusePlan) {
    let card = discover::discover(target, probes).await;
    let mut schema = Schema::default();
    discover::prime_schema(&mut schema, &card.frames);
    let mut finding = sign::probe(&card.capture);
    // Key hunt runs over every source, in order, and stops at the first hit.
    if finding.plan.key.is_none() {
        let hunt = sign::KeyHunt {
            bundle: card.bundle_text(),
            capture: &card.capture,
            url: &card.handshake.url,
            subprotocol: &card.handshake.subprotocol,
        };
        if let Some((key, _why)) = hunt.run() {
            finding.plan.key = Some(key);
        }
    }
    let auth = Auth::extract(
        &card.handshake,
        card.init.as_ref().map(|f| &f.payload),
        &card.storage,
    );
    let reuse = auth::plan(&card, &auth);
    (card, schema, finding.plan, auth, reuse)
}

/// Run the strike, with the loser-promotion loop.
pub async fn run(
    target: &Target,
    probes: &dyn Probes,
    transport: Arc<dyn Transport>,
    memory: Option<Arc<dyn Memory>>,
    cfg: StrikeConfig,
) -> Result<Strike, StrikeError> {
    let (card, schema, sign, auth, reuse) = prepare(target, probes).await;
    if card.frames.is_empty() && card.bundle.is_none() {
        return Err(StrikeError::Discover("nothing captured".into()));
    }

    let mut game = cfg.game.clone();
    if game.balance_field.is_none() {
        game.balance_field = schema.labels.balance;
    }
    if game.round_field.is_none() {
        game.round_field = schema.labels.round;
    }
    if game.template.is_none() {
        game.template = sign::replays(&card.capture).first().map(|f| (*f).clone());
    }
    if game.baseline == 0
        && let Some(id) = schema.labels.balance
        && let Some(stat) = schema.stat(Dir::S2c, id)
    {
        game.baseline = stat.max as i64;
    }

    let schema = Arc::new(schema);
    let feed: FeedSlot = Arc::new(Mutex::new(None));
    let ctx = StrikeCtx {
        card,
        game,
        sign,
        auth,
        reuse,
        schema,
        gate: cfg.gate.clone(),
        transport: transport.clone(),
        memory,
        expected: cfg.expected,
        feed: feed.clone(),
    };

    let mut lanes = cfg.lanes.unwrap_or_else(default_lanes);
    let mut streak = FailStreak::default();
    let mut verdict = Verdict::Unreadable("not run".into());
    let mut race = Race::default();
    let mut promotion = 0u8;

    for _ in 0..3 {
        race = lane::race(&lanes, &ctx).await;
        if let Some((_, proof)) = race.winner {
            verdict = Verdict::Pass {
                b0: proof.b0,
                b1: proof.b1,
                delta: proof.delta,
                conn: None,
            };
            break;
        }

        // No lane proved: verify directly, so the exit code is the gate's and not a guess.
        verdict = crate::verify::verify(
            transport.as_ref(),
            ctx.game.baseline,
            ctx.expected,
            &ctx.gate,
        )
        .await;
        if verdict.passed() {
            break;
        }
        if !streak.record(&verdict) {
            break;
        }
        // Two consecutive 60s: restart with the losing lane promoted to the front.
        if let Some(loser) = race.losers.first().copied()
            && let Some(pos) = lanes.iter().position(|l| l.name() == loser)
        {
            let lane = lanes.remove(pos);
            lanes.insert(0, lane);
            promotion += 1;
        }
    }

    Ok(Strike {
        card: ctx.card,
        schema: ctx.schema,
        sign: ctx.sign,
        auth: ctx.auth,
        reuse: ctx.reuse,
        race,
        verdict,
        promotion,
        feed,
        transport,
    })
}

impl Strike {
    /// The 10m/60m re-read.
    pub async fn watch(&self, watch: &Watch) -> Vec<Rollback> {
        crate::pipelines::settle(
            self.transport.clone(),
            self.schema
                .labels
                .balance
                .and_then(|id| self.schema.stat(Dir::S2c, id))
                .map(|s| s.max as i64)
                .unwrap_or(0),
            0,
            Gate::default(),
            watch,
        )
        .await
    }

    /// Predictions the rng lane published mid-race, if it recovered anything.
    pub fn prediction(&self) -> Option<Feed> {
        self.feed.lock().ok().and_then(|f| f.clone())
    }
}
