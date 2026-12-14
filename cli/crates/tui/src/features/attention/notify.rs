//! Desktop notifications and sounds obey separate focus rules and settings.

use std::cell::{Cell, RefCell};
use std::sync::LazyLock;

use regex::Regex;
use mcode_local::cli_config::{AttentionSoundName, Info};

use super::focus::{self, Focus, Skip, When};
use crate::app::Tui;

const DEFAULT_TITLE: &str = "Mcode";
const TITLE_LIMIT: usize = 80;
const MESSAGE_LIMIT: usize = 240;

#[derive(Default)]
pub struct Attention {
    pub(super) focus: Cell<Focus>,
    pub(super) program: RefCell<super::program_status::Sent>,
    pub sound: super::sound::Player,
}

impl Attention {
    pub fn focus(&self) -> Focus {
        self.focus.get()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub title: Option<String>,
    pub message: String,
    pub notification: Option<When>,
    pub sound: Option<Sound>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub name: AttentionSoundName,
    pub when: When,
    pub volume: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub ok: bool,
    pub notification: bool,
    pub sound: bool,
    pub skipped: Option<Skip>,
}

pub fn install(tui: &Tui) {
    focus::install(tui);
}

pub fn notify(tui: &Tui, request: &Request) -> Outcome {
    let destroyed = tui.app.is_quitting();
    let info = tui.settings.info();
    let overrides = info
        .attention
        .as_ref()
        .and_then(|attention| attention.sounds.clone())
        .unwrap_or_default();
    decide(
        &info,
        tui.attention.focus(),
        destroyed,
        request,
        |message, title| tui.app.notify(message, Some(title)),
        |name, volume| {
            tui.attention
                .sound
                .play(tui.app.session().context(), name, &overrides, volume)
        },
    )
}

/// `notify` without the terminal: `trigger` sends the notification and says whether the terminal took it; `play`
/// plays a sound at a volume and says whether it plays.
fn decide(
    info: &Info,
    focus: Focus,
    destroyed: bool,
    request: &Request,
    trigger: impl FnOnce(&str, &str) -> bool,
    play: impl FnOnce(AttentionSoundName, f32) -> bool,
) -> Outcome {
    let config = info.attention.clone().unwrap_or_default();
    let notifications = config.notifications.unwrap_or(false);
    let sounds = config.sound.unwrap_or(false);
    if !notifications && !sounds {
        return skipped(Skip::AttentionDisabled);
    }
    if destroyed {
        return skipped(Skip::RendererDestroyed);
    }
    let message = normalize_text(Some(&request.message), "", MESSAGE_LIMIT);
    if message.is_empty() {
        return skipped(Skip::EmptyMessage);
    }

    let notification_skip = focus::skip(request.notification.unwrap_or(When::Blurred), focus);
    let requested = notifications && request.notification.is_some();
    let notification = requested
        && notification_skip.is_none()
        && trigger(
            &message,
            &normalize_text(request.title.as_deref(), DEFAULT_TITLE, TITLE_LIMIT),
        );
    let requested_sound = request.sound.as_ref().filter(|_| sounds);
    let sound_skip = requested_sound.and_then(|sound| focus::skip(sound.when, focus));
    let volume = config.volume.map_or(0.4, |volume| volume.0);
    let sound = sound_skip.is_none()
        && requested_sound.is_some_and(|sound| {
            play(
                sound.name,
                super::sound::clamp_volume(sound.volume.unwrap_or(volume)),
            )
        });

    if !notification && !sound {
        if let Some(skip) = notification_skip.filter(|_| requested) {
            return skipped(skip);
        }
        if let Some(skip) = sound_skip {
            return skipped(skip);
        }
    }
    Outcome {
        ok: notification || sound,
        notification,
        sound,
        skipped: None,
    }
}

fn skipped(reason: Skip) -> Outcome {
    Outcome {
        skipped: Some(reason),
        ..Outcome::default()
    }
}

/// `normalizeText`: escape sequences and control characters removed, line breaks as one space, trimmed, at most
/// `limit` characters, else `fallback`.
fn normalize_text(input: Option<&str>, fallback: &str, limit: usize) -> String {
    static ANSI: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"\x1b\][^\x07\x1b\x{9c}]*(?:\x07|\x1b\\|\x{9c})",
            r"|[\x1b\x{9b}][\[\]()#;?]*(?:\d{1,4}(?:[;:]\d{0,4})*)?[\dA-PR-TZcf-nq-uy=><~]",
        ))
        .unwrap()
    });
    static BREAKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t]*[\r\n]+[ \t]*").unwrap());
    static CONTROLS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[\x00-\x09\x0b\x0c\x0e-\x1f\x7f-\x{9f}]").unwrap());
    let text = ANSI.replace_all(input.unwrap_or_default(), "");
    let text = BREAKS.replace_all(&text, " ");
    let text = CONTROLS.replace_all(&text, "");
    let text = text.trim();
    let text = if text.is_empty() { fallback } else { text };
    text.chars().take(limit).collect()
}
