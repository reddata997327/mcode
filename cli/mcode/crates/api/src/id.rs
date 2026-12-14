//! Identifiers start with 12 hex digits of `timestamp * 0x1000 + counter`, inverted for descending order, followed by
//! 14 random base-62 characters. The counter orders IDs minted within one millisecond.

use std::sync::Mutex;

const LENGTH: usize = 26;
const CHARS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

static CLOCK: Mutex<(i64, i64)> = Mutex::new((0, 0));

pub fn ascending() -> String {
    create(false, now())
}

pub fn descending() -> String {
    create(true, now())
}

/// A session ID, `ses_` and a descending identifier, so newer sessions sort first.
pub fn session() -> String {
    format!("ses_{}", descending())
}

/// A message ID, `msg_` and an ascending identifier.
pub fn message() -> String {
    format!("msg_{}", ascending())
}

/// A part ID, `prt_` and an ascending identifier.
pub fn part() -> String {
    format!("prt_{}", ascending())
}

pub fn create(descending: bool, timestamp: i64) -> String {
    let counter = {
        let mut clock = CLOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if clock.0 != timestamp {
            *clock = (timestamp, 0);
        }
        clock.1 += 1;
        clock.1
    };
    let current = timestamp.wrapping_mul(0x1000).wrapping_add(counter);
    let value = if descending { !current } else { current };
    let mut id = String::with_capacity(LENGTH);
    for index in 0..6 {
        id.push_str(&format!("{:02x}", (value >> (40 - 8 * index)) & 0xff));
    }
    let mut bytes = [0_u8; LENGTH - 12];
    rand::fill(&mut bytes);
    id.extend(
        bytes
            .iter()
            .map(|byte| char::from(CHARS[usize::from(*byte) % CHARS.len()])),
    );
    id
}

/// The same clock the client shows and the store times optimistic rows by: client-minted IDs must sort against the
/// server's IDs minted on that clock.
fn now() -> i64 {
    mcode_util::time::now_ms()
}
