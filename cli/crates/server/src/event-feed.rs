//! Rust counterpart of the TypeScript module `mcode/packages/server/src/event-feed.rs`.
//! SSE bus -> stream fan-out: subscriber queues of pre-rendered SSE frames,
//! optional type filters, capacity overflow, heartbeats. std-only.

#![allow(dead_code)]

use crate::json;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};

/// `SubscriberCapacity = 4096` pre-rendered frames per subscriber.
pub const SUBSCRIBER_CAPACITY: usize = 4096;
/// `Stream.tick("15 seconds")` heartbeat interval (see handlers/event.rs).
pub const HEARTBEAT_INTERVAL_SECONDS: u64 = 15;
pub const HEARTBEAT_FRAME: &str = ": heartbeat\n\n";

#[derive(Debug, Clone)]
pub struct Event {
    pub id: String,
    pub type_: String,
    /// Pre-encoded JSON payload.
    pub data: String,
}

impl Event {
    /// `Event.ID.create()`: time-ordered identifier.
    pub fn create() -> String {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let t = json::now_ms() as u64;
        format!(
            "evt_{}_{:04}",
            t,
            COUNTER.fetch_add(1, Ordering::Relaxed) % 10000
        )
    }
    /// Only public (`isMcodeEvent`) payloads are published; private event
    /// payloads are filtered at publish time by the caller.
    pub fn is_mcode_event(&self) -> bool {
        !self.type_.is_empty() && !self.type_.starts_with("internal.")
    }
}

/// `EventFeed.frame(event)`: `data: <json>\n\n` (SSE without an explicit
/// `event:`/`id:` line — the original encodes the whole event object as data).
/// The frame carries the envelope fields the client's typed event decoders
/// require: `created` (ms) and a `durable` `{aggregateID, seq, version}` doc
/// (ignored by variants that do not read it).
pub fn frame(event: &Event) -> Arc<str> {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    // Assembled by hand, and returned as a shared `Arc<str>`, because this is the hottest path in the process:
    // every delta of every stream crosses it. The old version parsed the payload back into a document, wrapped it,
    // serialized the envelope, and then cloned the resulting string once per subscriber.
    let data = event.data.trim();
    let mut out = String::with_capacity(data.len() + 160);
    out.push_str("data: {\"id\":\"");
    push_escaped(&mut out, &event.id);
    out.push_str("\",\"created\":");
    out.push_str(&json::now_ms().to_string());
    out.push_str(",\"type\":\"");
    push_escaped(&mut out, &event.type_);
    out.push_str("\",\"durable\":{\"aggregateID\":\"session\",\"seq\":");
    out.push_str(&SEQ.fetch_add(1, Ordering::Relaxed).to_string());
    out.push_str(",\"version\":1},\"data\":");
    out.push_str(if data.is_empty() { "{}" } else { data });
    out.push_str("}\n\n");
    Arc::from(out)
}

/// The JSON string escapes `json::write_str` produces: a quote, a backslash, and the control characters.
fn push_escaped(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
}

struct Subscriber {
    id: String,
    types: Option<Vec<String>>,
    queue: Mutex<VecDeque<Arc<str>>>,
    cond: Condvar,
    alive: Mutex<bool>,
}

impl Subscriber {
    fn matches(&self, type_: &str) -> bool {
        match &self.types {
            None => true,
            Some(types) if types.is_empty() => true,
            Some(types) => types
                .iter()
                .any(|t| t == type_ || (t.ends_with('.') && type_.starts_with(t))),
        }
    }
}

/// The event feed service (global singleton held by the server state).
#[derive(Default)]
pub struct EventFeed {
    subs: Mutex<HashMap<String, Arc<Subscriber>>>,
}

impl EventFeed {
    pub fn new() -> EventFeed {
        EventFeed::default()
    }

    /// `subscribe(types)`: register a subscriber; returns (stream id, receiver handle).
    pub fn subscribe(&self, types: Option<Vec<String>>) -> (String, Subscription) {
        let id = format!("sub_{}", Event::create());
        let sub = Arc::new(Subscriber {
            id: id.clone(),
            types,
            queue: Mutex::new(VecDeque::new()),
            cond: Condvar::new(),
            alive: Mutex::new(true),
        });
        self.subs.lock().unwrap().insert(id.clone(), sub.clone());
        let sid2 = id.clone();
        (id, Subscription { id: sid2, sub })
    }

    /// Publish to every matching subscriber. Overflow: the subscriber is
    /// deleted + failed (SubscriberOverflowError semantics).
    pub fn publish(&self, event: &Event) {
        if !event.is_mcode_event() {
            return;
        }
        let rendered = frame(event);
        let mut subs = self.subs.lock().unwrap();
        let mut dead = Vec::new();
        for (id, sub) in subs.iter() {
            if !sub.matches(&event.type_) {
                continue;
            }
            let mut q = sub.queue.lock().unwrap();
            if q.len() >= SUBSCRIBER_CAPACITY {
                // overflow: drop the subscriber
                dead.push(id.clone());
                *sub.alive.lock().unwrap() = false;
                sub.cond.notify_all();
                continue;
            }
            q.push_back(rendered.clone());
            sub.cond.notify_all();
        }
        for id in dead {
            subs.remove(&id);
        }
    }

    /// Global `fail(error)`: clear all subscribers.
    pub fn fail(&self) {
        let mut subs = self.subs.lock().unwrap();
        for (_, sub) in subs.iter() {
            *sub.alive.lock().unwrap() = false;
            sub.cond.notify_all();
        }
        subs.clear();
    }

    /// `Extension { open(streamID, send) }`: out-of-bus catch-up source
    /// (SpaceStore attaches snapshot pages through this).
    pub fn push_to(&self, stream_id: &str, frames: Vec<String>) {
        let subs = self.subs.lock().unwrap();
        if let Some(sub) = subs.get(stream_id) {
            let mut q = sub.queue.lock().unwrap();
            for f in frames {
                if q.len() >= SUBSCRIBER_CAPACITY {
                    break;
                }
                q.push_back(Arc::from(f));
            }
            sub.cond.notify_all();
        }
    }
}

/// Receiver side of `feed.subscribe`.
pub struct Subscription {
    pub id: String,
    sub: Arc<Subscriber>,
}

impl Subscription {
    /// Block for the next frame; `heartbeat_tick` is how long to wait before
    /// returning None so the caller can emit a heartbeat (None + true flags
    /// a closed stream: `haltStrategy: "left"`).
    pub fn recv_timeout(&self, timeout: std::time::Duration) -> Option<(Option<Arc<str>>, bool)> {
        let deadline = std::time::Instant::now() + timeout;
        let mut q = self.sub.queue.lock().unwrap();
        let guard_alive = self.sub.alive.lock().unwrap();
        loop {
            if !*guard_alive {
                return Some((None, true)); // closed
            }
            if let Some(frame) = q.pop_front() {
                return Some((Some(frame), false));
            }
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                return Some((None, false)); // heartbeat tick
            }
            // the predicate releases the wait the moment a frame is queued, so an event published now is
            // delivered now — not at the next heartbeat tick
            let (nq, _) = self
                .sub
                .cond
                .wait_timeout_while(q, remaining, |queue| queue.is_empty())
                .unwrap();
            q = nq;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(type_: &str, data: &str) -> Event {
        Event {
            id: "evt_1".into(),
            type_: type_.into(),
            data: data.into(),
        }
    }

    #[test]
    fn frame_carries_the_payload_unchanged() {
        let first = frame(&event("session.text.delta", r#"{"delta":"hi","n":1}"#));
        let body = first
            .strip_prefix("data: ")
            .and_then(|rest| rest.strip_suffix("\n\n"))
            .expect("an SSE data frame");
        let doc = json::parse(body).expect("valid json");
        assert_eq!(doc.get("id").and_then(|v| v.as_str()), Some("evt_1"));
        assert_eq!(
            doc.get("type").and_then(|v| v.as_str()),
            Some("session.text.delta")
        );
        assert_eq!(
            doc.get("data")
                .and_then(|d| d.get("delta"))
                .and_then(|v| v.as_str()),
            Some("hi")
        );
        assert!(doc.get("created").and_then(|v| v.as_i64()).is_some());
        assert_eq!(
            doc.get("durable")
                .and_then(|d| d.get("aggregateID"))
                .and_then(|v| v.as_str()),
            Some("session")
        );
        // an empty payload is still an object, as the client's decoders expect
        let empty = frame(&event("t", ""));
        assert!(empty.contains(r#""data":{}"#), "{empty}");
    }

    #[test]
    fn a_subscriber_gets_what_it_matches() {
        let feed = EventFeed::new();
        let (_, sub) = feed.subscribe(Some(vec!["session.".into()]));
        feed.publish(&event("session.text.delta", r#"{"delta":"x"}"#));
        feed.publish(&event("server.connected", r#"{}"#));
        let (frame, closed) = sub
            .recv_timeout(std::time::Duration::from_secs(1))
            .expect("a frame or a heartbeat");
        assert!(!closed);
        let frame = frame.expect("the matching frame");
        assert!(frame.contains("session.text.delta"), "{frame}");
        let (next, _) = sub
            .recv_timeout(std::time::Duration::from_millis(20))
            .expect("a tick");
        assert!(next.is_none(), "the filtered event was not queued");
    }

    #[test]
    fn an_overflowing_subscriber_is_dropped() {
        let feed = EventFeed::new();
        let (id, sub) = feed.subscribe(None);
        for i in 0..SUBSCRIBER_CAPACITY {
            feed.publish(&event("session.text.delta", &format!(r#"{{"i":{i}}}"#)));
        }
        feed.publish(&event("session.text.delta", r#"{"i":-1}"#));
        let (_, closed) = sub
            .recv_timeout(std::time::Duration::from_millis(50))
            .expect("a frame");
        assert!(closed, "the queue overflowed and the subscriber was closed");
        assert!(!feed.subs.lock().expect("subs").contains_key(&id));
    }
}
