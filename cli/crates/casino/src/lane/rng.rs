//! `rng`: recover the generator from outcomes, then feed the other lanes.
//!
//! `rng` is not a lane that wins alone. It samples, solves, and publishes the next N values into
//! the shared feed; `forge` and `replay` read that feed while they are still running. Unrecovered
//! generators stay statistical and keep sampling, which costs nothing because the lane was already
//! started in parallel.

use std::sync::{Arc, Mutex};

use crate::lane::{Artifact, ArtifactSink, Fut, Lane, LaneOutcome, StrikeCtx};

/// 200 samples is the floor the spec sets; MT19937 needs 624.
pub const SAMPLES: usize = 624;

/// Predictions fed to `forge`/`replay` while they run.
#[derive(Clone, Debug, Default)]
pub struct Feed {
    pub kind: &'static str,
    /// Next values, oldest first. Taken one per writer.
    pub next: Vec<u64>,
}

impl Feed {
    pub fn take(&self) -> Option<u64> {
        self.next.first().copied()
    }
}

/// A recovered LCG: `x' = (a*x + c) mod m`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lcg {
    pub a: u64,
    pub c: u64,
    pub m: u64,
    pub x: u64,
}

impl Lcg {
    pub fn advance(&mut self) -> u64 {
        self.x = ((u128::from(self.a) * u128::from(self.x) + u128::from(self.c))
            % u128::from(self.m)) as u64;
        self.x
    }

    /// Predict `n` values without consuming the cursor.
    pub fn peek(&self, n: usize) -> Vec<u64> {
        let mut me = *self;
        (0..n).map(|_| me.advance()).collect()
    }
}

/// Solve an unknown modulus, multiplier and increment from consecutive outputs.
///
/// `m` divides `t_{i+2}*t_i - t_{i+1}²` for `t_i = x_{i+1} - x_i`, so the gcd of those terms is
/// the modulus up to a small factor; the samples are then replayed to reject that factor.
pub fn solve_lcg(xs: &[u64]) -> Option<Lcg> {
    if xs.len() < 4 {
        return None;
    }
    let diffs: Vec<i128> = xs
        .windows(2)
        .map(|w| i128::from(w[1]) - i128::from(w[0]))
        .collect();
    let mut zeros: Vec<u128> = Vec::new();
    for w in diffs.windows(3) {
        let d = w[2]
            .checked_mul(w[0])?
            .checked_sub(w[1].checked_mul(w[1])?)?;
        if d != 0 {
            zeros.push(d.unsigned_abs());
        }
    }
    if zeros.is_empty() {
        return None;
    }
    let g = zeros.into_iter().fold(0u128, gcd128);
    if g <= 1 {
        return None;
    }
    // The gcd is the modulus times a small factor: try the quotients, smallest modulus first
    // (a sequence consistent with two moduli is only a longer one), and let the replay reject
    // the ones that do not hold.
    for k in (1..=4096u128).rev() {
        if !g.is_multiple_of(k) {
            continue;
        }
        let m = g / k;
        if m <= 1 || m > u128::from(u64::MAX) {
            continue;
        }
        let m = m as u64;
        if xs.iter().any(|x| *x >= m) {
            continue;
        }
        if let Some(lcg) = with_modulus(xs, m) {
            return Some(lcg);
        }
    }
    None
}

fn with_modulus(xs: &[u64], m: u64) -> Option<Lcg> {
    let d0 = (i128::from(xs[1]) - i128::from(xs[0])).rem_euclid(i128::from(m)) as u64;
    let d1 = (i128::from(xs[2]) - i128::from(xs[1])).rem_euclid(i128::from(m)) as u64;
    let a = mul_mod(d1, inv_mod(d0, m)?, m);
    let c = xs[1].wrapping_sub(mul_mod(a, xs[0], m)) % m;
    let mut me = Lcg { a, c, m, x: xs[0] };
    // Replay from the first sample: the first `next()` must reproduce xs[1].
    for want in &xs[1..] {
        if me.advance() != *want {
            return None;
        }
    }
    // Leave the cursor on the last sample, so `peek` sees the same future as the source.
    me.x = *xs.last()?;
    Some(me)
}

fn gcd128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((u128::from(a) * u128::from(b)) % u128::from(m)) as u64
}

pub fn inv_mod(a: u64, m: u64) -> Option<u64> {
    let (mut old_r, mut r) = (i128::from(a), i128::from(m));
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
    }
    if old_r != 1 {
        return None; // not invertible: `a` and `m` share a factor
    }
    Some(old_s.rem_euclid(i128::from(m)) as u64)
}

/// MT19937, enough to reconstruct and predict.
#[derive(Clone, Debug)]
pub struct Mt {
    state: [u32; 624],
    index: usize,
}

impl Mt {
    pub fn new(seed: u32) -> Self {
        let mut state = [0u32; 624];
        state[0] = seed;
        for i in 1..624 {
            state[i] = 1812433253u32
                .wrapping_mul(state[i - 1] ^ (state[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        Self { state, index: 624 }
    }

    /// Rebuild the state from 624 consecutive outputs.
    pub fn from_outputs(out: &[u32]) -> Option<Self> {
        if out.len() < 624 {
            return None;
        }
        let mut state = [0u32; 624];
        for (i, v) in out.iter().take(624).enumerate() {
            state[i] = untemper(*v);
        }
        Some(Self { state, index: 624 })
    }

    fn twist(&mut self) {
        for i in 0..624 {
            let y = (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % 624] & 0x7fff_ffff);
            let mut next = self.state[(i + 397) % 624] ^ (y >> 1);
            if y & 1 != 0 {
                next ^= 0x9908_b0df;
            }
            self.state[i] = next;
        }
        self.index = 0;
    }

    pub fn next_u32(&mut self) -> u32 {
        if self.index >= 624 {
            self.twist();
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }

    pub fn peek(&self, n: usize) -> Vec<u32> {
        let mut me = self.clone();
        (0..n).map(|_| me.next_u32()).collect()
    }
}

fn untemper(y: u32) -> u32 {
    // Undo temper in reverse order: >>18, then the two left-xors, then >>11. Inverting a left
    // xor needs the fixpoint iteration; inverting a right xor is one xor per shift distance.
    let a = y ^ (y >> 18);
    let mut b = a;
    for _ in 0..3 {
        b = a ^ ((b << 15) & 0xefc6_0000);
    }
    let mut c = b;
    for _ in 0..5 {
        c = b ^ ((c << 7) & 0x9d2c_5680);
    }
    c ^ (c >> 11) ^ (c >> 22)
}

/// What the lane could prove about the generator.
#[derive(Clone, Debug, PartialEq)]
pub enum Recovered {
    Lcg(Lcg),
    Mt(Vec<u32>),
    /// Sampled but not solved: the lane keeps going statistically and never blocks a sibling.
    Stateless,
}

pub struct Rng;

impl Lane for Rng {
    fn name(&self) -> &'static str {
        "rng"
    }

    fn run<'a>(&'a self, ctx: &'a StrikeCtx, sink: ArtifactSink) -> Fut<'a, LaneOutcome> {
        Box::pin(async move {
            let outcomes = match ctx.transport.outcomes(SAMPLES).await {
                Ok(v) if !v.is_empty() => v,
                Ok(_) => {
                    return LaneOutcome {
                        proof: None,
                        note: "rng: no outcomes".into(),
                    };
                }
                Err(e) => {
                    return LaneOutcome {
                        proof: None,
                        note: format!("rng: {e}"),
                    };
                }
            };
            let xs: Vec<u64> = outcomes.iter().map(|o| *o as u64).collect();

            if let Some(lcg) = solve_lcg(&xs) {
                let feed = Feed {
                    kind: "lcg",
                    next: lcg.peek(32),
                };
                sink.emit(Artifact::State(
                    "lcg".into(),
                    format!("a={} c={} m={}", lcg.a, lcg.c, lcg.m).into_bytes(),
                ));
                publish(ctx, feed);
                return LaneOutcome {
                    proof: None,
                    note: format!("rng: lcg recovered (m={})", lcg.m),
                };
            }

            let u32s: Vec<u32> = outcomes.iter().map(|o| *o as u32).collect();
            if let Some(mt) = Mt::from_outputs(&u32s) {
                let next: Vec<u64> = mt.peek(32).into_iter().map(u64::from).collect();
                sink.emit(Artifact::State(
                    "mt19937".into(),
                    format!("state={} outputs", u32s.len()).into_bytes(),
                ));
                publish(
                    ctx,
                    Feed {
                        kind: "mt19937",
                        next,
                    },
                );
                return LaneOutcome {
                    proof: None,
                    note: "rng: mt19937 recovered".into(),
                };
            }

            sink.emit(Artifact::Note(format!(
                "rng: unsolved after {} samples, keeping statistical",
                xs.len()
            )));
            LaneOutcome {
                proof: None,
                note: "rng: statistical only".into(),
            }
        })
    }
}

fn publish(ctx: &StrikeCtx, feed: Feed) {
    // std mutex, never held across an await: the lock is taken, written, released.
    if let Ok(mut slot) = ctx.feed.lock() {
        *slot = Some(feed);
    }
}

/// The shared feed type, aliased so callers do not build the mutex by hand.
pub type FeedSlot = Arc<Mutex<Option<Feed>>>;
