//! `mem`: native or webview clients.
//!
//! Read the writable heap, scan for the balance, write it, force a refresh, read it back. When two
//! writes are needed the server is recomputing, so `mem` demotes itself to a display-only patch
//! and lets `forge` carry the lane — which is why this lane never blocks on a failed write.

use bytes::{Bytes, BytesMut};

use crate::lane::{Artifact, ArtifactSink, Fut, Lane, LaneOutcome, StrikeCtx};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ty {
    I32,
    I64,
    F64,
}

impl Ty {
    pub fn width(self) -> usize {
        match self {
            Self::I32 => 4,
            Self::I64 | Self::F64 => 8,
        }
    }
}

/// Every offset in `buf` holding `value` as `ty`. Aligned on the type width, because a client
/// stores its balances in a struct, not at an arbitrary byte.
pub fn scan(buf: &[u8], value: i64, ty: Ty) -> Vec<usize> {
    let w = ty.width();
    let mut out = Vec::new();
    let mut at = 0;
    while at + w <= buf.len() {
        if matches(buf, at, value, ty) {
            out.push(at);
        }
        at += w;
    }
    out
}

fn matches(buf: &[u8], at: usize, value: i64, ty: Ty) -> bool {
    match ty {
        Ty::I32 => {
            i32::from_le_bytes([buf[at], buf[at + 1], buf[at + 2], buf[at + 3]]) as i64 == value
        }
        Ty::I64 => {
            i64::from_le_bytes([
                buf[at],
                buf[at + 1],
                buf[at + 2],
                buf[at + 3],
                buf[at + 4],
                buf[at + 5],
                buf[at + 6],
                buf[at + 7],
            ]) == value
        }
        Ty::F64 => {
            let bits = u64::from_le_bytes([
                buf[at],
                buf[at + 1],
                buf[at + 2],
                buf[at + 3],
                buf[at + 4],
                buf[at + 5],
                buf[at + 6],
                buf[at + 7],
            ]);
            (f64::from_bits(bits) - value as f64).abs() < f64::EPSILON
        }
    }
}

/// Re-scan after the value changed: the offsets that still hold the old value are the pointer
/// chains, the rest were the display.
pub fn narrow(buf: &[u8], candidates: &[usize], value: i64, ty: Ty) -> Vec<usize> {
    candidates
        .iter()
        .copied()
        .filter(|at| *at + ty.width() <= buf.len() && matches(buf, *at, value, ty))
        .collect()
}

pub fn write_at(buf: &mut [u8], at: usize, value: i64, ty: Ty) -> bool {
    if at + ty.width() > buf.len() {
        return false;
    }
    match ty {
        Ty::I32 => buf[at..at + 4].copy_from_slice(&(value as i32).to_le_bytes()),
        Ty::I64 => buf[at..at + 8].copy_from_slice(&value.to_le_bytes()),
        Ty::F64 => buf[at..at + 8].copy_from_slice(&(value as f64).to_bits().to_le_bytes()),
    }
    true
}

/// `i32 5000;5000;` pointer chains: a value repeated with a small stride, the layout of a struct
/// with more than one balance copy.
pub fn chains(buf: &[u8], value: i64) -> Vec<(usize, usize)> {
    let hits = scan(buf, value, Ty::I32);
    let mut out = Vec::new();
    for w in hits.windows(2) {
        if let [a, b] = w {
            let stride = b - a;
            if (4..=32).contains(&stride) {
                out.push((*a, stride));
            }
        }
    }
    out
}

pub struct Mem;

impl Lane for Mem {
    fn name(&self) -> &'static str {
        "mem"
    }

    fn run<'a>(&'a self, ctx: &'a StrikeCtx, sink: ArtifactSink) -> Fut<'a, LaneOutcome> {
        Box::pin(async move {
            let Some(memory) = &ctx.memory else {
                return LaneOutcome {
                    proof: None,
                    note: "mem: no memory seam".into(),
                };
            };
            if ctx.schema.labels.balance.is_none() {
                return LaneOutcome {
                    proof: None,
                    note: "mem: balance not labelled".into(),
                };
            }
            let target = ctx.game.baseline + ctx.expected;
            let mut writes = 0;

            for region in memory.regions().into_iter().filter(|r| r.writable()) {
                let Ok(buf) = memory.read(region.base, region.len).await else {
                    continue;
                };
                let mut buf: BytesMut = buf;
                let (mut hits, mut ty) = (scan(&buf, ctx.game.baseline, Ty::I32), Ty::I32);
                if hits.is_empty() {
                    (hits, ty) = (scan(&buf, ctx.game.baseline, Ty::I64), Ty::I64);
                }
                if hits.is_empty() {
                    (hits, ty) = (scan(&buf, ctx.game.baseline, Ty::F64), Ty::F64);
                }
                if hits.is_empty() {
                    continue;
                }
                sink.emit(Artifact::Note(format!(
                    "mem: {} hits in {:x}+{}",
                    hits.len(),
                    region.base,
                    region.len
                )));
                sink.emit(Artifact::Blob(
                    "mem/hits.bin".to_string(),
                    Bytes::copy_from_slice(&u32_slice(&hits)),
                ));

                for at in hits {
                    if !write_at(&mut buf, at, target, ty) {
                        continue;
                    }
                    if memory
                        .write(region.base, Bytes::copy_from_slice(&buf))
                        .await
                        .is_err()
                    {
                        continue;
                    }
                    writes += 1;
                    let _ = memory.refresh().await;
                    if let Some(proof) = ctx.prove().await {
                        return LaneOutcome {
                            proof: Some(proof),
                            note: format!("mem: wrote {writes} time(s) at {:x}", region.base + at),
                        };
                    }
                    // A second write attempt means the server recomputes: stay as a display patch
                    // and let forge take over.
                    if writes >= 2 {
                        sink.emit(Artifact::Note(
                            "mem: server recomputed after one write; display-only".into(),
                        ));
                        return LaneOutcome {
                            proof: None,
                            note: "mem: display-only, forge carries".into(),
                        };
                    }
                }
            }
            LaneOutcome {
                proof: None,
                note: "mem: no region held the balance".into(),
            }
        })
    }
}

fn u32_slice(v: &[usize]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len() * 4);
    for n in v {
        out.extend_from_slice(&(*n as u32).to_le_bytes());
    }
    out
}
