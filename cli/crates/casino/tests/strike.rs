use std::sync::{Arc, Mutex};
use std::time::Duration;

use bytes::Bytes;
use mcode_casino::auth::{Auth, Bind, ReusePlan};
use mcode_casino::card::{Game, Storage, Target};
use mcode_casino::discover::Probes;
use mcode_casino::frame::{Dir, Frame, Handshake, Opcode};
use mcode_casino::lane::forge::Forge;
use mcode_casino::lane::{
    ArtifactSink, Fut, Lane, LaneOutcome, Memory, Proof, Race, StrikeCtx, Transport,
};
use mcode_casino::proto::schema::Schema;
use mcode_casino::proto::wire::write_varint;
use mcode_casino::sign::{SignKind, SignPlan};
use mcode_casino::strike::{self, StrikeConfig};
use mcode_casino::verify::{Gate, Verdict, verify};

/// A scripted server: `balance` before any settle, `after` once a settle has been sent.
struct Fake {
    inner: Mutex<FakeState>,
}

struct FakeState {
    conns: u32,
    sent: Vec<(u32, Bytes)>,
    balance: i64,
    after: i64,
}

impl Fake {
    fn new(balance: i64, after: i64) -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(FakeState {
                conns: 0,
                sent: Vec::new(),
                balance,
                after,
            }),
        })
    }
}

impl Transport for Fake {
    fn connect(&self) -> Fut<'_, Result<u32, String>> {
        Box::pin(async move {
            let mut s = self.inner.lock().unwrap();
            s.conns += 1;
            Ok(s.conns)
        })
    }

    fn send(&self, conn: u32, payload: Bytes) -> Fut<'_, Result<(), String>> {
        Box::pin(async move {
            let mut s = self.inner.lock().unwrap();
            s.sent.push((conn, payload));
            s.balance = s.after;
            Ok(())
        })
    }

    fn recv(&self, _conn: u32) -> Fut<'_, Result<Bytes, String>> {
        Box::pin(async { Ok(Bytes::new()) })
    }

    fn read_balance(&self) -> Fut<'_, Result<i64, String>> {
        Box::pin(async move { Ok(self.inner.lock().unwrap().balance) })
    }

    fn serve_bundle(&self, _bundle: Bytes) -> Fut<'_, Result<(), String>> {
        Box::pin(async { Ok(()) })
    }

    fn reload(&self) -> Fut<'_, Result<(), String>> {
        Box::pin(async { Ok(()) })
    }

    fn outcomes(&self, n: usize) -> Fut<'_, Result<Vec<i64>, String>> {
        Box::pin(async move { Ok((0..n as i64).collect()) })
    }
}

/// A balance that reads a script; the last value repeats.
struct Scripted {
    values: Mutex<Vec<i64>>,
}

impl Scripted {
    fn new(values: Vec<i64>) -> Self {
        Self {
            values: Mutex::new(values),
        }
    }
}

impl mcode_casino::verify::Balance for Scripted {
    fn read(&self) -> Fut<'_, Result<i64, String>> {
        Box::pin(async move {
            let mut v = self.values.lock().unwrap();
            if v.is_empty() {
                return Err("exhausted".into());
            }
            let next = if v.len() > 1 { v.remove(0) } else { v[0] };
            Ok(next)
        })
    }
}

fn zero_gate() -> Gate {
    Gate {
        settle: Duration::ZERO,
        reconcile: Duration::ZERO,
        poll: Duration::ZERO,
    }
}

#[tokio::test]
async fn gate_passes_only_with_the_expected_delta() {
    let ok = Scripted::new(vec![1100, 1100]);
    let v = verify(&ok, 1000, 100, &zero_gate()).await;
    assert_eq!(v.exit_code(), 0);
    assert!(matches!(v, Verdict::Pass { .. }));

    let wrong = Scripted::new(vec![1200, 1200]);
    let v = verify(&wrong, 1000, 100, &zero_gate()).await;
    assert_eq!(v.exit_code(), 60);
    assert!(matches!(v, Verdict::WrongDelta { got: 200, .. }));

    let drifted = Scripted::new(vec![1100, 900, 900, 900]);
    let v = verify(&drifted, 1000, 100, &zero_gate()).await;
    assert_ne!(v.exit_code(), 0);
}

#[tokio::test]
async fn gate_polls_through_a_running_reconcile() {
    let settle = Scripted::new(vec![1100, 500, 900, 1100, 1100]);
    let gate = Gate {
        settle: Duration::ZERO,
        reconcile: Duration::from_millis(200),
        poll: Duration::from_millis(1),
    };
    let v = verify(&settle, 1000, 100, &gate).await;
    assert!(v.passed(), "{v:?}");
}

struct Win;
impl Lane for Win {
    fn name(&self) -> &'static str {
        "forge"
    }
    fn run<'a>(&'a self, _ctx: &'a StrikeCtx, sink: ArtifactSink) -> Fut<'a, LaneOutcome> {
        Box::pin(async move {
            sink.emit(mcode_casino::lane::Artifact::Note("win".into()));
            LaneOutcome {
                proof: Some(Proof {
                    b0: 1100,
                    b1: 1100,
                    delta: 100,
                }),
                note: "proved".into(),
            }
        })
    }
}

struct Lose;
impl Lane for Lose {
    fn name(&self) -> &'static str {
        "mem"
    }
    fn run<'a>(&'a self, _ctx: &'a StrikeCtx, sink: ArtifactSink) -> Fut<'a, LaneOutcome> {
        Box::pin(async move {
            sink.emit(mcode_casino::lane::Artifact::Note("lost".into()));
            tokio::time::sleep(Duration::from_millis(5)).await;
            LaneOutcome {
                proof: None,
                note: "nothing".into(),
            }
        })
    }
}

fn ctx(transport: Arc<dyn Transport>, memory: Option<Arc<dyn Memory>>) -> StrikeCtx {
    StrikeCtx {
        card: Default::default(),
        game: Game::new(100, 1000),
        sign: SignPlan {
            kind: SignKind::HmacSha256,
            off: 0,
            len: 32,
            mac_range: 0..0,
            key: Some(b"k".to_vec()),
        },
        auth: Auth::default(),
        reuse: ReusePlan {
            bind: Bind::None,
            attach: false,
            in_place: true,
        },
        schema: Arc::new(Schema::default()),
        gate: zero_gate(),
        transport,
        memory,
        expected: 100,
        feed: Arc::new(Mutex::new(None)),
    }
}

#[tokio::test]
async fn race_stops_at_the_first_proof_and_keeps_artifacts() {
    let transport = Fake::new(1000, 1100);
    let c = ctx(transport, None);
    let lanes: Vec<Box<dyn Lane>> = vec![Box::new(Lose), Box::new(Win)];
    let raced: Race = mcode_casino::lane::race(&lanes, &c).await;
    assert_eq!(raced.winner.map(|(n, _)| n), Some("forge"));
    assert!(!raced.artifacts.is_empty(), "losing artifacts are kept");
    assert_eq!(raced.losers, vec!["mem"]);
}

struct FakeProbes {
    frames: Vec<Frame>,
}

impl Probes for FakeProbes {
    fn bundle(&self, _t: &Target) -> Fut<'_, Result<Bytes, String>> {
        Box::pin(async { Ok(Bytes::from_static(b"var cc=1;/* cocos2d */")) })
    }
    fn ws(&self, _t: &Target) -> Fut<'_, Result<(Handshake, Vec<Frame>), String>> {
        let frames = self.frames.clone();
        Box::pin(async move {
            Ok((
                Handshake {
                    url: "wss://game.example/ws?token=abc".into(),
                    ..Handshake::default()
                },
                frames,
            ))
        })
    }
    fn storage(&self, _t: &Target) -> Fut<'_, Result<Storage, String>> {
        Box::pin(async {
            Ok(Storage {
                local: vec![("access_token".into(), "eyJhbGciOiJIUzI1NiJ9.e30.sig".into())],
                ..Storage::default()
            })
        })
    }
    fn rest(&self, _t: &Target) -> Fut<'_, Result<Vec<(String, String)>, String>> {
        Box::pin(async { Ok(vec![("x-trace".into(), "1".into())]) })
    }
}

fn settle_frame(ts: u64) -> Frame {
    let mut body = Vec::new();
    write_varint(&mut body, 1 << 3);
    write_varint(&mut body, 1100);
    write_varint(&mut body, (2 << 3) | 2);
    write_varint(&mut body, 8);
    body.extend_from_slice(b"round-01");
    Frame::new(Dir::C2s, ts, Opcode::Binary, Bytes::from(body), 0)
}

#[tokio::test]
async fn strike_runs_discover_then_a_lane_and_verifies() {
    let transport = Fake::new(1000, 1100);
    let probes = FakeProbes {
        frames: vec![settle_frame(10)],
    };
    let cfg = StrikeConfig {
        game: Game {
            scale: 100,
            template: Some(settle_frame(10)),
            balance_field: Some(1),
            round_field: Some(2),
            baseline: 1000,
        },
        expected: 100,
        gate: zero_gate(),
        lanes: Some(vec![Box::new(Forge)]),
    };
    let t = Target {
        origin: "https://game.example".into(),
        bundle: Some("https://game.example/app.js".into()),
        ws: Some("wss://game.example/ws".into()),
        rest: Some("https://game.example/api".into()),
        headers: Vec::new(),
    };
    let out = strike::run(&t, &probes, transport, None, cfg)
        .await
        .expect("strike");
    assert!(out.verdict.passed(), "{:?}", out.verdict);
    assert!(out.race.winner.is_some());
    assert_eq!(out.card.engine.map(|e| e.label()), Some("cocos2d-x".into()));
}
