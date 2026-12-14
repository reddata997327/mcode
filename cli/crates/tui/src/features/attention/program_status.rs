//! OSC 7501 publishes a root summary and records for pending sessions. Clear the root before releasing the terminal.

use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use romatui::native::{ProgramKind, ProgramState, ProgramStatus};

use crate::prelude::*;
use crate::tabs::Attention;

const APP: &str = "mcode";
const ROOT: &str = "";

#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    pub id: String,
    pub title: Option<String>,
    pub state: PendingState,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PendingState {
    Working,
    Blocked { kind: ProgramKind, message: String },
}

/// One record as it is sent, owning its text. `Clear` records carry only the ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub state: ProgramState,
    pub id: String,
    pub app: Option<&'static str>,
    pub title: Option<String>,
    pub message: Option<String>,
}

impl Record {
    fn clear(id: &str) -> Self {
        Self {
            state: ProgramState::Clear,
            id: id.to_owned(),
            app: None,
            title: None,
            message: None,
        }
    }

    fn status(&self) -> ProgramStatus<'_> {
        ProgramStatus {
            state: self.state,
            id: &self.id,
            app: self.app.unwrap_or_default(),
            title: self.title.as_deref().unwrap_or_default(),
            message: self.message.as_deref().unwrap_or_default(),
            progress: None,
        }
    }
}

/// Terminal records by ID, in insertion order.
pub type Sent = IndexMap<String, Record>;

/// Send changed status records.
pub fn sync(tui: &Tui) {
    let reports = reports(&pending(tui));
    let mut sent = tui.attention.program.borrow_mut();
    update(&mut sent, &reports, |record| {
        tui.app.set_program_status(record.status())
    });
}

pub fn clear(tui: &Tui) {
    let mut sent = tui.attention.program.borrow_mut();
    send(&mut sent, ROOT, Record::clear(ROOT), |record| {
        tui.app.set_program_status(record.status())
    });
}

/// The open tabs, then the viewed session, each once, that wait on the user or work.
fn pending(tui: &Tui) -> Vec<Pending> {
    let viewed = match &*tui.route() {
        Route::Session { .. } => tui.tabs.current(tui),
        _ => None,
    };
    let mut ids = tui.tabs.open_ids(tui);
    ids.extend(viewed);
    let mut seen = std::collections::HashSet::new();
    ids.retain(|id| seen.insert(id.clone()));
    ids.into_iter()
        .filter_map(|id| {
            let status = tui.tabs.status(tui, &id);
            let state = match status.attention {
                Some(Attention::Permission) => PendingState::Blocked {
                    kind: ProgramKind::Permission,
                    message: "Permission needs input".to_owned(),
                },
                Some(Attention::Question) => PendingState::Blocked {
                    kind: ProgramKind::Question,
                    message: "Input needs response".to_owned(),
                },
                None if status.busy => PendingState::Working,
                None => return None,
            };
            Some(Pending {
                title: title(tui, &id),
                id,
                state,
            })
        })
        .collect()
}

/// Prefer the stored session title; fall back to its timestamp.
fn title(tui: &Tui, id: &str) -> Option<String> {
    tui.data.read(|state| {
        let info = state.session(&SessionID(id.to_owned()))?;
        Some(
            info.title
                .clone()
                .unwrap_or_else(|| crate::dialogs::session_list::title(info)),
        )
    })
}

/// `createProgramStatus`'s effect: clears the records of sessions no longer pending, then sends each report that
/// differs from the one sent. `send` says whether the terminal took the record.
fn update(
    sent: &mut Sent,
    reports: &IndexMap<String, Record>,
    mut deliver: impl FnMut(&Record) -> bool,
) {
    let gone: Vec<String> = sent
        .keys()
        .filter(|key| key.as_str() != ROOT && !reports.contains_key(*key))
        .cloned()
        .collect();
    for key in gone {
        send(sent, &key, Record::clear(&key), &mut deliver);
    }
    for (key, record) in reports {
        if sent.get(key) != Some(record) {
            send(sent, key, record.clone(), &mut deliver);
        }
    }
}

fn send(sent: &mut Sent, key: &str, record: Record, deliver: impl FnOnce(&Record) -> bool) {
    if !deliver(&record) {
        return;
    }
    if record.state == ProgramState::Clear {
        sent.shift_remove(key);
        return;
    }
    sent.insert(key.to_owned(), record);
}

pub fn reports(sessions: &[Pending]) -> IndexMap<String, Record> {
    std::iter::once((ROOT.to_owned(), root(sessions)))
        .chain(sessions.iter().map(|session| {
            let id = record_id(&session.id);
            let record = record(session, &id);
            (id, record)
        }))
        .collect()
}

fn root(sessions: &[Pending]) -> Record {
    let blocked: Vec<&Pending> = sessions
        .iter()
        .filter(|session| matches!(session.state, PendingState::Blocked { .. }))
        .collect();
    let working = sessions.len() - blocked.len();
    let summary = |state, message: String| Record {
        state,
        id: ROOT.to_owned(),
        app: Some(APP),
        title: None,
        message: Some(message),
    };
    match (blocked.as_slice(), working) {
        ([one], _) => record(one, ROOT),
        ([first, ..], _) => {
            let kind = |session: &Pending| match session.state {
                PendingState::Blocked { kind, .. } => Some(kind),
                PendingState::Working => None,
            };
            let same = blocked.iter().all(|session| kind(session) == kind(first));
            summary(
                ProgramState::Blocked(kind(first).filter(|_| same)),
                format!("{} sessions need input", blocked.len()),
            )
        }
        ([], 1) => record(&sessions[0], ROOT),
        ([], 0) => Record {
            state: ProgramState::Idle,
            id: ROOT.to_owned(),
            app: Some(APP),
            title: None,
            message: None,
        },
        ([], count) => summary(ProgramState::Working, format!("{count} sessions working")),
    }
}

fn record(session: &Pending, id: &str) -> Record {
    let (state, message) = match &session.state {
        PendingState::Working => (ProgramState::Working, None),
        PendingState::Blocked { kind, message } => (
            ProgramState::Blocked(Some(*kind)),
            clip(Some(message), 2048),
        ),
    };
    Record {
        state,
        id: id.to_owned(),
        app: Some(APP),
        title: clip(session.title.as_deref(), 192),
        message,
    }
}

/// `recordID`: record IDs must be 1 to 32 bytes of `[A-Za-z0-9_.+-]`, but session IDs only need a `ses` prefix.
fn record_id(id: &str) -> String {
    let valid = (1..=32).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_.+-".contains(&byte));
    if valid {
        return id.to_owned();
    }
    format!(
        "ses_{}",
        &mcode_util::hash::sha256_hex(id.as_bytes())[..16]
    )
}

/// `clip`: records reject control characters and oversized fields, so the text becomes one line within `bytes`,
/// cut with an ellipsis.
fn clip(input: Option<&str>, bytes: usize) -> Option<String> {
    static CONTROLS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\x00-\x1f\x7f-\x{9f}]+").unwrap());
    static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\s\x{feff}]+").unwrap());
    let text = CONTROLS.replace_all(input.unwrap_or_default(), " ");
    let text = SPACE.replace_all(&text, " ");
    let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if text.is_empty() {
        return None;
    }
    if text.len() <= bytes {
        return Some(text.to_owned());
    }
    // Leave room for the 3-byte ellipsis and drop a character the byte cut split.
    let cut = (0..=bytes - 3)
        .rev()
        .find(|&index| text.is_char_boundary(index))
        .unwrap_or(0);
    Some(format!("{}…", text[..cut].trim_end_matches('\u{fffd}')))
}
