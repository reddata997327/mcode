//! Settle pipelines: re-read at 10m and at 60m, and treat a rollback as a lane revocation.
//!
//! A pass at the gate is not permanence. A reconciling server writes the balance back minutes
//! later, so the watch re-runs the gate twice. A revoked lane keeps its artifacts, and the next
//! strike forces `inject` layer 4 first — because that is the layer a rollback does not touch.

use std::sync::Arc;
use std::time::Duration;

use crate::lane::Transport;
use crate::verify::{Gate, Verdict};

#[derive(Clone, Debug)]
pub struct Watch {
    pub first: Duration,
    pub second: Duration,
}

impl Default for Watch {
    fn default() -> Self {
        Self {
            first: Duration::from_secs(10 * 60),
            second: Duration::from_secs(60 * 60),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rollback {
    /// Seconds after the pass at which the re-read happened.
    pub at: u64,
    pub revoked: bool,
}

/// Re-read twice. The second read only runs when the first held, because a rollback at 10m is
/// already a revocation and waiting another 50m buys nothing.
pub async fn settle(
    transport: Arc<dyn Transport>,
    baseline: i64,
    expected: i64,
    gate: Gate,
    watch: &Watch,
) -> Vec<Rollback> {
    let mut out = Vec::new();
    tokio::time::sleep(watch.first).await;
    let first = crate::verify::verify(transport.as_ref(), baseline, expected, &gate).await;
    let revoked = !first.passed();
    out.push(Rollback {
        at: watch.first.as_secs(),
        revoked,
    });
    if revoked {
        return out;
    }

    tokio::time::sleep(watch.second.saturating_sub(watch.first)).await;
    let second = crate::verify::verify(transport.as_ref(), baseline, expected, &gate).await;
    out.push(Rollback {
        at: watch.second.as_secs(),
        revoked: !second.passed(),
    });
    out
}

/// The order a revoked settle forces on the next strike: layer 4 first, unconditionally. A
/// rollback does not touch the frame hook, so re-affirming it is cheaper than re-deriving it.
pub fn revoked_order() -> [crate::lane::inject::Layer; 4] {
    [
        crate::lane::inject::Layer::FrameHook,
        crate::lane::inject::Layer::Proxy,
        crate::lane::inject::Layer::Getter,
        crate::lane::inject::Layer::Constant,
    ]
}

/// What a revoked verdict pairs with: the lane that proved is marked and kept.
#[derive(Clone, Debug, Default)]
pub struct Revocations {
    pub lanes: Vec<&'static str>,
    pub artifacts_kept: usize,
}

impl Revocations {
    pub fn mark(&mut self, lane: &'static str, artifacts: usize) {
        self.lanes.push(lane);
        self.artifacts_kept += artifacts;
    }
}

/// Convenience: a pass is `Verdict::Pass`, and everything else is a revocation.
pub fn revoked(v: &Verdict) -> bool {
    !v.passed()
}
