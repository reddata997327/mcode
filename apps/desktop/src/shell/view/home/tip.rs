//! Provider connect hint at Home's foot (`providers/connect/tip.tsx`, `home/route.tsx`, #64885).
//!
//! Shown while no provider is connected and not dismissed within the last 30 days. State lives in
//! `mcode_kernel::StateSlots` (never a process-wide thread-local) and writes to storage only
//! when `s.persists()` is true.

use std::cell::Cell;

use mcode_kernel::Slot;

use super::*;

/// `dismissalDuration`: 30 days in ms.
const DISMISSAL_MS: i64 = 30 * 24 * 60 * 60 * 1000;
/// `Persist.global("new-session.provider-tip")`.
const GLOBAL: &str = "mcode.global.dat";
const KEY: &str = "new-session.provider-tip";

pub static PROVIDER_TIP: Slot<ProviderTipState> = Slot::new();

#[derive(Default)]
pub struct ProviderTipState {
    dismissed_at: Cell<Option<i64>>,
}

impl ProviderTipState {
    fn read(&self) -> i64 {
        if let Some(at) = self.dismissed_at.get() {
            return at;
        }
        let at = crate::storage::json(GLOBAL, KEY)
            .and_then(|v| v["dismissedAt"].as_f64())
            .map_or(0, |ms| ms as i64);
        self.dismissed_at.set(Some(at));
        at
    }
}

pub fn dismiss(s: &mut App, tx: &mut Tx) {
    let now = *s.now_ms;
    s.kernel.slots.get_mut(&PROVIDER_TIP).dismissed_at.set(Some(now));
    if s.persists() {
        crate::storage::set_json(GLOBAL, KEY, &serde_json::json!({ "dismissedAt": now }));
    }
    tx.animated();
}

/// `anyConnection`: returns `None` until `dir`'s integrations (or the default location's) have
/// loaded (unless a non-keyless model already confirms a connection), preventing a premature flash
/// for Console/Go users while integrations are still loading.
fn any_connection(s: &App, dir: Option<&str>) -> Option<bool> {
    let models = &s.composer_ext.pickers.catalog.models;
    let beyond_free = models.iter().any(|m| m.provider() != "opencode" || !m.free());
    if beyond_free {
        return Some(true);
    }
    let list = s.integrations(dir)?;
    Some(list.iter().any(|i| !i.connections.is_empty()))
}

fn render(s: &App, _p: &Pal, _from_settings: bool, _dir: Option<&str>) -> Vec<El> {
    // Sign-in is removed: the home provider tip no longer renders.
    return vec![];
}

/// Bottom fade and centered hint over Home's scroller when nothing is connected.
pub(super) fn tip(s: &App, p: &Pal) -> Vec<El> {
    render(s, p, true, None)
}

/// The same hint at the new-session page's foot, without the fade (`new-session/view.tsx`'s
/// `NewSessionTips`): Desktop shows it there as on Home, connecting in-place on the draft without
/// abandoning it or spawning a second tab.
pub(crate) fn new_session(s: &App, p: &Pal) -> Option<El> {
    let dir = Some(s.draft_dir()).filter(|d| !d.is_empty());
    render(s, p, false, dir).pop()
}

/// Nothing connected, and not dismissed in the last 30 days.
fn visible(s: &App, dir: Option<&str>) -> bool {
    let dismissed = s.kernel.slots.get(&PROVIDER_TIP).read();
    any_connection(s, dir) == Some(false) && s.now_minute_ms() - dismissed >= DISMISSAL_MS
}
