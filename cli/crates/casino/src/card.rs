//! The card `discover` fills, and the two things every lane reads from it.
//!
//! A lane never calls `discover` and never blocks on it: the card is read-only after
//! `discover` returns, and a field that is missing is `None`, not an error.

use bytes::Bytes;

use crate::frame::{Capture, Frame, Handshake};

/// What the site is running. `fingerprint` scores these against the bundle text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Engine {
    Cocos2dX,
    UnityWebgl,
    Spine,
    Phaser,
    GodotWasm,
    /// The bundle matched nothing; the string is the strongest marker that was found.
    Custom(String),
}

impl Engine {
    pub fn label(&self) -> String {
        match self {
            Self::Cocos2dX => "cocos2d-x".into(),
            Self::UnityWebgl => "unity-webgl".into(),
            Self::Spine => "spine".into(),
            Self::Phaser => "phaser".into(),
            Self::GodotWasm => "godot-wasm".into(),
            Self::Custom(m) => format!("custom:{m}"),
        }
    }

    /// Score every engine in the order `discover` trusts them. Highest score wins; a tie keeps
    /// both (the card only stores the winner, the report keeps the list).
    pub fn fingerprint(bundle: &str) -> Vec<(Engine, u32)> {
        const RULES: &[(&str, &[&str], u32)] = &[
            (
                "cocos2d-x",
                &[
                    "cc.game",
                    "cc.director",
                    "cocos2d",
                    "CCBoot",
                    "jsb.reflection",
                    "cc.assetManager",
                ],
                10,
            ),
            (
                "unity-webgl",
                &[
                    "UnityLoader",
                    "unityInstance",
                    "Module.cwrap",
                    ".data.unityweb",
                    "unityFramework",
                ],
                10,
            ),
            (
                "spine",
                &[
                    "spine-ts",
                    "SkeletonRenderer",
                    "spine.Bone",
                    "AnimationStateData",
                ],
                8,
            ),
            (
                "phaser",
                &["Phaser.Game", "phaser.js", "Phaser.Scene", "Phaser."],
                8,
            ),
            (
                "godot-wasm",
                &[
                    "Godot(",
                    "godot.engine",
                    "Engine(\"Godot",
                    ".wasm.framework",
                ],
                10,
            ),
        ];
        let mut out: Vec<(Engine, u32)> = RULES
            .iter()
            .map(|(name, needles, weight)| {
                let hits = needles.iter().filter(|n| bundle.contains(*n)).count() as u32;
                let engine = match *name {
                    "cocos2d-x" => Engine::Cocos2dX,
                    "unity-webgl" => Engine::UnityWebgl,
                    "spine" => Engine::Spine,
                    "phaser" => Engine::Phaser,
                    "godot-wasm" => Engine::GodotWasm,
                    _ => unreachable!(),
                };
                (engine, hits * weight)
            })
            .filter(|(_, score)| *score > 0)
            .collect();
        out.sort_by_key(|(_, score)| core::cmp::Reverse(*score));
        if out.is_empty() {
            let marker = ["webpack", "vite", "rollup", "parcel"]
                .iter()
                .find(|m| bundle.contains(*m))
                .map(|m| (*m).to_string())
                .unwrap_or_else(|| "unknown".into());
            out.push((Engine::Custom(marker), 1));
        }
        out
    }
}

/// Browser-side state `storage.rs` dumps. Values stay raw: a token is bytes, not a JSON string.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Storage {
    pub local: Vec<(String, String)>,
    pub session: Vec<(String, String)>,
    pub idb: Vec<(String, String)>,
    pub cookies: Vec<(String, String)>,
}

impl Storage {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.local
            .iter()
            .chain(&self.session)
            .chain(&self.idb)
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Every value containing `needle`, used by `auth::extract` for a token hunt.
    pub fn find(&self, needle: &str) -> Vec<(&str, &str)> {
        self.local
            .iter()
            .chain(&self.session)
            .chain(&self.idb)
            .filter(|(k, v)| k.contains(needle) || v.contains(needle))
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect()
    }
}

/// The target itself: where to fetch, where to talk, what to send.
#[derive(Clone, Debug, Default)]
pub struct Target {
    pub origin: String,
    pub bundle: Option<String>,
    pub ws: Option<String>,
    pub rest: Option<String>,
    pub headers: Vec<(String, String)>,
}

/// What a lane needs to know about the game itself — read off observed traffic, never guessed.
#[derive(Clone, Debug)]
pub struct Game {
    /// Minor units per major unit: a balance of `5000` in a field that shows `$50.00` is `100`.
    pub scale: i64,
    /// The frame `forge` starts from: a real settle `c2s` for this game.
    pub template: Option<Frame>,
    /// Field id of the balance in the template's message, once `schema` labels it.
    pub balance_field: Option<u32>,
    /// Field id of the round id, used by the settle detector.
    pub round_field: Option<u32>,
    /// Observed baseline balance, in minor units.
    pub baseline: i64,
}

impl Game {
    pub fn new(scale: i64, baseline: i64) -> Self {
        Self {
            scale,
            template: None,
            balance_field: None,
            round_field: None,
            baseline,
        }
    }

    /// `100` means cents in the observed field, so a `+500` major-unit write is `+50000`.
    pub fn to_minor(&self, major: i64) -> i64 {
        major.saturating_mul(self.scale)
    }
}

/// Everything `discover` collected. Read-only for the rest of the strike.
#[derive(Clone, Debug, Default)]
pub struct Card {
    pub engine: Option<Engine>,
    pub bundle: Option<Bytes>,
    pub ws: Option<String>,
    pub rest: Option<String>,
    pub init: Option<Frame>,
    pub headers: Vec<(String, String)>,
    pub storage: Storage,
    pub frames: Vec<Frame>,
    pub handshake: Handshake,
    pub capture: Capture,
}

impl Card {
    pub fn frames_on(&self, conn: u32) -> impl Iterator<Item = &Frame> {
        self.frames.iter().filter(move |f| f.conn == conn)
    }

    /// The conn a socket-bound `forge` must stay on: the one that carried the init frame.
    pub fn bound_conn(&self) -> Option<u32> {
        self.init
            .as_ref()
            .map(|f| f.conn)
            .or_else(|| self.frames.first().map(|f| f.conn))
    }

    /// Bundle as text, for the inject and sign probes.
    pub fn bundle_text(&self) -> Option<&str> {
        self.bundle
            .as_deref()
            .and_then(|b| core::str::from_utf8(b).ok())
    }
}
