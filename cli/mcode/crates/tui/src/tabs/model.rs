//! Tab model operations return `None` for unchanged lists so callers can skip a write.

use serde::{Deserialize, Serialize};

pub const NEW_SESSION_TAB_TITLE: &str = "New session";
pub const SESSION_TAB_WIDTH: usize = 22;
pub const SESSION_TAB_MAX_WIDTH: usize = 32;
pub const SESSION_TAB_MIN_WIDTH: usize = 8;
const CLOSED_SESSION_TAB_LIMIT: usize = 25;
const SESSION_TAB_HISTORY_LIMIT: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tab {
    #[serde(rename = "sessionID")]
    pub session_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl Tab {
    pub fn new(session_id: impl Into<String>, title: Option<String>) -> Self {
        Self {
            session_id: session_id.into(),
            title,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    Activity,
    Error,
}

pub fn complete(unread: Option<Unread>, busy: bool) -> bool {
    unread == Some(Unread::Activity) && !busy
}

pub fn overflow_width(count: usize) -> usize {
    count.to_string().len() + 2
}

pub fn detail(
    project: &str,
    current: Option<&str>,
    default: Option<&str>,
    worktree: bool,
) -> String {
    let branch = current.filter(|current| worktree && Some(*current) != default);
    match branch {
        Some(branch) if !project.is_empty() => format!("{project} ⎇ {branch}"),
        Some(branch) => branch.to_owned(),
        None => project.to_owned(),
    }
}

pub fn open(tabs: &[Tab], tab: Tab) -> Option<Vec<Tab>> {
    let Some(index) = tabs
        .iter()
        .position(|item| item.session_id == tab.session_id)
    else {
        let mut next = tabs.to_vec();
        next.push(tab);
        return Some(next);
    };
    if tab.title.is_none() || tab.title.as_deref() == Some("") || tabs[index].title == tab.title {
        return None;
    }
    let mut next = tabs.to_vec();
    next[index].title = tab.title;
    Some(next)
}

/// `closeSessionTab`: the tabs without `session` (`None` when it is not open), and the tab to select next (right,
/// then left). Another TUI sharing the tab list may already have closed the tab, so its last known index still
/// picks the neighbour that took its place.
pub fn close(
    tabs: &[Tab],
    session: &str,
    last_index: Option<usize>,
) -> (Option<Vec<Tab>>, Option<String>) {
    let Some(index) = tabs.iter().position(|tab| tab.session_id == session) else {
        let next = last_index.and_then(|index| tabs.get(index.min(tabs.len().saturating_sub(1))));
        return (None, next.map(|tab| tab.session_id.clone()));
    };
    let next = tabs
        .get(index + 1)
        .or_else(|| index.checked_sub(1).and_then(|before| tabs.get(before)))
        .map(|tab| tab.session_id.clone());
    (
        Some(
            tabs.iter()
                .filter(|tab| tab.session_id != session)
                .cloned()
                .collect(),
        ),
        next,
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closed {
    pub tab: Tab,
    pub index: usize,
}

pub fn record_closed(stack: &mut Vec<Closed>, tab: Tab, index: usize) {
    stack.retain(|entry| entry.tab.session_id != tab.session_id);
    stack.push(Closed { tab, index });
    let excess = stack.len().saturating_sub(CLOSED_SESSION_TAB_LIMIT);
    stack.drain(..excess);
}

/// `reopenSessionTab`: pops entries (the newest, or `session`'s) until one is not open, and puts it back at its
/// position. The stack loses every entry it walked past.
pub fn reopen(
    stack: &mut Vec<Closed>,
    tabs: &[Tab],
    session: Option<&str>,
) -> Option<(Vec<Tab>, String)> {
    while !stack.is_empty() {
        let index = match session {
            Some(session) => stack
                .iter()
                .position(|entry| entry.tab.session_id == session)?,
            None => stack.len() - 1,
        };
        let entry = stack.remove(index);
        if tabs
            .iter()
            .any(|tab| tab.session_id == entry.tab.session_id)
        {
            continue;
        }
        let mut next = tabs.to_vec();
        next.insert(entry.index.min(tabs.len()), entry.tab.clone());
        return Some((next, entry.tab.session_id));
    }
    None
}

pub fn reorder(tabs: &[Tab], session: &str, index: usize) -> Option<Vec<Tab>> {
    let from = tabs.iter().position(|tab| tab.session_id == session)?;
    let to = index.min(tabs.len().saturating_sub(1));
    if from == to {
        return None;
    }
    let mut next = tabs.to_vec();
    let tab = next.remove(from);
    next.insert(to, tab);
    Some(next)
}

pub fn cycle<'a>(
    tabs: &'a [Tab],
    active: Option<&str>,
    forward: bool,
    matches: impl Fn(&Tab) -> bool,
) -> Option<&'a Tab> {
    let count = tabs.len() as isize;
    if count == 0 {
        return None;
    }
    let direction = if forward { 1 } else { -1 };
    let start = match tabs
        .iter()
        .position(|tab| Some(tab.session_id.as_str()) == active)
    {
        Some(index) => index as isize,
        None if forward => -1,
        None => 0,
    };
    (0..count)
        .map(|offset| {
            &tabs[(start + direction * (offset + 1) + count * 2).rem_euclid(count) as usize]
        })
        .find(|tab| matches(tab))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History {
    pub entries: Vec<String>,
    /// `-1` before the first history entry.
    pub index: isize,
}

impl History {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            index: -1,
        }
    }

    fn at(&self, index: isize) -> Option<&String> {
        usize::try_from(index)
            .ok()
            .and_then(|index| self.entries.get(index))
    }

    pub fn record(&mut self, session: &str) {
        if self.at(self.index).map(String::as_str) == Some(session) {
            return;
        }
        self.entries.truncate((self.index + 1) as usize);
        self.entries.push(session.to_owned());
        let excess = self.entries.len().saturating_sub(SESSION_TAB_HISTORY_LIMIT);
        self.entries.drain(..excess);
        self.index = self.entries.len() as isize - 1;
    }

    pub fn step(&mut self, tabs: &[Tab], active: Option<&str>, forward: bool) -> Option<String> {
        let open = |session: &str| tabs.iter().any(|tab| tab.session_id == session);
        let Some(active) = active else {
            return self.at(self.index).filter(|session| open(session)).cloned();
        };
        let candidates: Vec<usize> = if forward {
            ((self.index + 1).max(0) as usize..self.entries.len()).collect()
        } else {
            (0..self.index.max(0) as usize).rev().collect()
        };
        let target = candidates
            .into_iter()
            .find(|&index| self.entries[index] != active && open(&self.entries[index]))?;
        self.index = target as isize;
        Some(self.entries[target].clone())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub start: usize,
    pub widths: Vec<usize>,
    pub before: usize,
    pub after: usize,
    pub total: usize,
}

impl Layout {
    pub fn visible(&self) -> std::ops::Range<usize> {
        self.start..self.start + self.widths.len()
    }
}

pub fn layout(
    tabs: &[&str],
    active: Option<&str>,
    available: i64,
    previous_start: usize,
) -> Layout {
    if tabs.is_empty() {
        return Layout::default();
    }
    let count = tabs.len();
    let active_index = active.and_then(|active| tabs.iter().position(|tab| *tab == active));
    let fit = |width: i64| -> usize {
        let width = width.max(0);
        let fitted = match active_index {
            None => width / SESSION_TAB_MIN_WIDTH as i64,
            Some(_) => {
                1 + (width - SESSION_TAB_WIDTH as i64).div_euclid(SESSION_TAB_MIN_WIDTH as i64)
            }
        };
        fitted.clamp(1, count as i64) as usize
    };
    let markers = |start: usize, visible: usize| {
        (if start > 0 { overflow_width(start) } else { 0 })
            + (if start + visible < count {
                overflow_width(count - start - visible)
            } else {
                0
            })
    };
    let mut visible = fit(available);
    let mut start = previous_start;
    for attempt in (0..=3).rev() {
        let bounded = start.min(count - visible);
        start = match active_index {
            Some(index) if index < bounded => index,
            Some(index) if index >= bounded + visible => index + 1 - visible,
            _ => bounded,
        }
        .min(count - visible);
        let next = fit(available - markers(start, visible) as i64);
        if next == visible || attempt == 0 {
            break;
        }
        visible = next;
    }
    let before = start;
    let after = count - start - visible;
    let content = (available - markers(start, visible) as i64).max(1) as usize;
    let roomy = content >= SESSION_TAB_WIDTH * visible;
    let total = if roomy {
        content.min(SESSION_TAB_MAX_WIDTH * visible)
    } else {
        content
    };
    let active_visible = active_index.filter(|index| (start..start + visible).contains(index));
    if roomy || active_index.is_none() {
        let width = total / visible;
        let remainder = total - width * visible;
        return Layout {
            start,
            widths: (0..visible)
                .map(|index| width + usize::from(index < remainder))
                .collect(),
            before,
            after,
            total,
        };
    }
    let inactive = if visible == 1 {
        0
    } else {
        ((total - SESSION_TAB_WIDTH.min(total)) / (visible - 1))
            .clamp(SESSION_TAB_MIN_WIDTH, SESSION_TAB_WIDTH)
    };
    let active_width = if visible == 1 {
        total
    } else {
        // An overfull strip can exhaust the active width; drawing still reserves one cell.
        total.saturating_sub(inactive * (visible - 1))
    };
    Layout {
        start,
        widths: (start..start + visible)
            .map(|index| {
                if Some(index) == active_visible {
                    active_width
                } else {
                    inactive
                }
            })
            .collect(),
        before,
        after,
        total,
    }
}
