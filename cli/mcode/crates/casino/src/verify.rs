//! The only gate.
//!
//! Everything before it is a claim; this is the check. Two reads with three seconds between them:
//! a server that reconciles will show `b1 != b0`, and a pass is `b1 == b0` *and* `b0 - baseline ==
//! expected`. Exit code 60 on failure, because a caller that scripted the strike reads the code,
//! not the log.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use crate::frame::ConnId;

/// Exit code of a failed verify. Two in a row cancel the strike and promote the losing lane.
pub const EXIT_FAIL: i32 = 60;

/// A balance read: fresh socket or fresh page, never the mutated client.
pub trait Balance: Send + Sync {
    fn read(&self) -> Pin<Box<dyn Future<Output = Result<i64, String>> + Send + '_>>;
}

#[derive(Clone, Debug)]
pub struct Gate {
    /// Wait between the two reads. 3s in production.
    pub settle: Duration,
    /// Total time to keep polling while a reconcile is running.
    pub reconcile: Duration,
    /// Time between polls once the first two reads disagreed.
    pub poll: Duration,
}

impl Default for Gate {
    fn default() -> Self {
        Self {
            settle: Duration::from_secs(3),
            reconcile: Duration::from_secs(60),
            poll: Duration::from_secs(1),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass {
        b0: i64,
        b1: i64,
        delta: i64,
        conn: Option<ConnId>,
    },
    /// `b1` never settled back to `b0` inside the reconcile window.
    Unsettled { b0: i64, b1: i64, polls: u32 },
    /// Settled, but the delta is not the one that was claimed.
    WrongDelta {
        b0: i64,
        b1: i64,
        got: i64,
        expected: i64,
    },
    /// The read itself failed.
    Unreadable(String),
}

impl Verdict {
    pub fn passed(&self) -> bool {
        matches!(self, Self::Pass { .. })
    }

    pub fn exit_code(&self) -> i32 {
        if self.passed() { 0 } else { EXIT_FAIL }
    }
}

/// Steps 1–5 of the verify section.
pub async fn verify<B: Balance + ?Sized>(
    bal: &B,
    baseline: i64,
    expected: i64,
    gate: &Gate,
) -> Verdict {
    let b0 = match bal.read().await {
        Ok(v) => v,
        Err(e) => return Verdict::Unreadable(e),
    };
    tokio::time::sleep(gate.settle).await;
    let mut b1 = match bal.read().await {
        Ok(v) => v,
        Err(e) => return Verdict::Unreadable(e),
    };

    // `b1 != b0` means a reconcile is running: poll until it stops changing, or give up.
    let mut polls = 0u32;
    let deadline = tokio::time::Instant::now() + gate.reconcile;
    while b1 != b0 && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(gate.poll).await;
        polls += 1;
        match bal.read().await {
            Ok(v) => b1 = v,
            Err(e) => return Verdict::Unreadable(e),
        }
    }
    if b1 != b0 {
        return Verdict::Unsettled { b0, b1, polls };
    }

    let delta = b0 - baseline;
    if delta != expected {
        return Verdict::WrongDelta {
            b0,
            b1,
            got: delta,
            expected,
        };
    }
    Verdict::Pass {
        b0,
        b1,
        delta,
        conn: None,
    }
}

/// Two consecutive `60`s are a strike restart, not a retry: the loser is promoted.
#[derive(Debug, Default)]
pub struct FailStreak(pub u8);

impl FailStreak {
    pub fn record(&mut self, verdict: &Verdict) -> bool {
        if verdict.passed() {
            self.0 = 0;
            false
        } else {
            self.0 = self.0.saturating_add(1);
            self.0 >= 2
        }
    }
}
