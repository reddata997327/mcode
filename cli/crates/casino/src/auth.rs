//! Auth extraction and reuse.
//!
//! A token from an init frame is not enough on its own: an IP-bound server rejects it from a new
//! egress, and a socket-bound server rejects it on a new socket. `plan` says which of the two
//! binds was observed, so `forge` can decide between a fresh socket and in-place mutation.

use bytes::Bytes;

use crate::card::{Card, Storage};
use crate::frame::{ConnId, Handshake};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Auth {
    pub token: Option<String>,
    pub uid: Option<String>,
    pub sig: Option<Vec<u8>>,
    /// `Authorization: Bearer …` when the token came from there rather than from storage.
    pub bearer: Option<String>,
}

impl Auth {
    pub fn extract(handshake: &Handshake, init: Option<&bytes::Bytes>, storage: &Storage) -> Self {
        let mut out = Self::default();

        if let Some(h) = handshake.header("authorization") {
            let token = h
                .strip_prefix("Bearer ")
                .or_else(|| h.strip_prefix("bearer "));
            if let Some(t) = token {
                out.token = Some(t.trim().to_owned());
                out.bearer = Some(h.to_owned());
            }
        }
        for (k, v) in &handshake.cookies {
            let lower = k.to_ascii_lowercase();
            if out.token.is_none()
                && (lower.contains("session") || lower.contains("token") || lower.contains("auth"))
            {
                out.token = Some(v.clone());
            }
        }
        if out.token.is_none() {
            for key in [
                "token",
                "access_token",
                "auth",
                "session",
                "jwt",
                "accessToken",
            ] {
                if let Some(v) = storage.get(key) {
                    out.token = Some(v.to_owned());
                    break;
                }
            }
        }
        if out.token.is_none() {
            for (_, v) in storage.find("eyJ") {
                if v.starts_with("eyJ") {
                    out.token = Some(v.to_owned());
                    break;
                }
            }
        }
        if out.uid.is_none() {
            for key in [
                "uid",
                "user_id",
                "userId",
                "player_id",
                "playerId",
                "account",
            ] {
                if let Some(v) = storage.get(key) {
                    out.uid = Some(v.to_owned());
                    break;
                }
            }
        }
        if out.sig.is_none()
            && let Some(init) = init
            && init.len() == 32
        {
            // An init frame that is exactly one 32-byte value is a candidate hmac; the sign
            // probes still own the real decision.
            out.sig = Some(init.to_vec());
        }
        out
    }

    pub fn claims(&self) -> Option<serde_json::Value> {
        jwt_claims(self.token.as_deref()?)
    }
}

/// Decode a jwt payload without verifying it: the claims are for `uid`, not for trust.
pub fn jwt_claims(token: &str) -> Option<serde_json::Value> {
    use base64::Engine as _;
    let payload = token.split('.').nth(1)?;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// How the session is nailed down. Socket is the stronger bind: `forge` must not open a new one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Bind {
    Ip { egress: Option<String> },
    Socket { conn: ConnId },
    None,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReusePlan {
    pub bind: Bind,
    /// Attach the captured token on a fresh socket.
    pub attach: bool,
    /// Stay on the captured conn and mutate in place.
    pub in_place: bool,
}

impl ReusePlan {
    pub fn usable(&self) -> bool {
        self.attach || self.in_place
    }
}

/// Decide reuse from what the card kept. `X-Forwarded-For`, a cookie token and one conn per
/// account point at ip binding; an init frame with a socket id points at socket binding.
pub fn plan(card: &Card, auth: &Auth) -> ReusePlan {
    let socket_bound = card
        .handshake
        .init_s2c
        .as_ref()
        .is_some_and(|f| f.payload.len() >= 8)
        && card.bound_conn().is_some();
    let ip_bound = card.handshake.header("x-forwarded-for").is_some()
        || card.handshake.cookie("cf_clearance").is_some();

    if ip_bound {
        ReusePlan {
            bind: Bind::Ip {
                egress: card.handshake.header("x-real-ip").map(str::to_owned),
            },
            attach: auth.token.is_some(),
            in_place: false,
        }
    } else if socket_bound {
        ReusePlan {
            bind: Bind::Socket {
                conn: card.bound_conn().unwrap_or(0),
            },
            attach: false,
            in_place: true,
        }
    } else {
        ReusePlan {
            bind: Bind::None,
            attach: auth.token.is_some(),
            in_place: true,
        }
    }
}

/// A token survived the round trip when a fresh socket reads the same balance it captured.
pub fn reuse_confirmed(captured: i64, fresh: i64) -> bool {
    captured == fresh
}

/// The frame `forge` mutates, as bytes: `template` with the sig removed if the plan says the tag
/// lives at the tail, so the body and tag are edited separately.
pub fn split_tag(template: &Bytes, plan: &crate::sign::SignPlan) -> (Vec<u8>, Vec<u8>) {
    if plan.len == 0 || template.len() < plan.off + plan.len {
        return (template.to_vec(), Vec::new());
    }
    (
        template[..plan.off].to_vec(),
        template[plan.off..plan.off + plan.len].to_vec(),
    )
}
