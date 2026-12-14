//! `discover`: fills the card the lanes read, without ever blocking a lane.
//!
//! Four probes run at once — the bundle, the websocket, browser storage and the REST base. Every
//! one of them is fallible and none of them is required: a card with only `ws` set still lets
//! `replay` run, and a card with only `bundle` set still lets `inject` run.

use bytes::Bytes;

use crate::card::{Card, Engine, Storage, Target};
use crate::frame::{Capture, Frame, Handshake};
use crate::lane::Fut;

/// The network seam of discovery. Each call is independent so they can run in parallel.
pub trait Probes: Send + Sync {
    fn bundle(&self, t: &Target) -> Fut<'_, Result<Bytes, String>>;
    /// Open one socket, record the handshake and the first ten frames, keep it warm.
    fn ws(&self, t: &Target) -> Fut<'_, Result<(Handshake, Vec<Frame>), String>>;
    fn storage(&self, t: &Target) -> Fut<'_, Result<Storage, String>>;
    /// Confirm the REST base answers (and record its auth headers if it does).
    fn rest(&self, t: &Target) -> Fut<'_, Result<Vec<(String, String)>, String>>;
}

/// What `discover` learned, never `Result`: a lane reads what is there.
pub async fn discover(t: &Target, p: &dyn Probes) -> Card {
    let (bundle, ws, storage, rest) = tokio::join!(p.bundle(t), p.ws(t), p.storage(t), p.rest(t));

    let mut card = Card {
        rest: t.rest.clone(),
        ws: t.ws.clone(),
        headers: t.headers.clone(),
        ..Card::default()
    };
    if let Ok(b) = bundle {
        card.engine = Engine::fingerprint(core::str::from_utf8(&b).unwrap_or_default())
            .into_iter()
            .next()
            .map(|(e, _)| e);
        card.bundle = Some(b);
    }
    if let Ok((handshake, frames)) = ws {
        card.init = frames
            .iter()
            .find(|f| f.dir == crate::frame::Dir::C2s)
            .cloned();
        card.handshake = handshake;
        card.frames = frames;
        card.capture = Capture {
            handshake: card.handshake.clone(),
            frames: card.frames.clone(),
        };
    }
    if let Ok(s) = storage {
        card.storage = s;
    }
    if let Ok(h) = rest {
        for (k, v) in h {
            if !card
                .headers
                .iter()
                .any(|(hk, _)| hk.eq_ignore_ascii_case(&k))
            {
                card.headers.push((k, v));
            }
        }
    }
    card
}

/// Rebuild the card from a saved capture, for an offline `proto`/`sign` pass.
pub fn from_capture(handshake: Handshake, frames: Vec<Frame>) -> Card {
    Card {
        handshake: handshake.clone(),
        frames: frames.clone(),
        capture: Capture { handshake, frames },
        ..Card::default()
    }
}

/// Feed every captured frame through the schema. Returns the same frames, for chaining.
pub fn prime_schema(schema: &mut crate::proto::schema::Schema, frames: &[Frame]) {
    for f in frames {
        schema.observe(f);
    }
}
