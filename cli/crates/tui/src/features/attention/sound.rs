//! Prefer configured sounds over bundled ones. The audio engine starts on demand; headless clients mix without a
//! playback device.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;

use mcode_local::cli_config::{AttentionSoundName, AttentionSounds};
use romatui::audio::{Audio, Sound};
use romatui::native::Context;

const BUNDLED: [(&str, &[u8]); 5] = [
    (
        "bip-bop-01.mp3",
        include_bytes!("../../../../../../assets/ui/src/assets/audio/bip-bop-01.mp3"),
    ),
    (
        "bip-bop-03.mp3",
        include_bytes!("../../../../../../assets/ui/src/assets/audio/bip-bop-03.mp3"),
    ),
    (
        "staplebops-06.mp3",
        include_bytes!("../../../../../../assets/ui/src/assets/audio/staplebops-06.mp3"),
    ),
    (
        "nope-03.mp3",
        include_bytes!("../../../../../../assets/ui/src/assets/audio/nope-03.mp3"),
    ),
    (
        "yup-01.mp3",
        include_bytes!("../../../../../../assets/ui/src/assets/audio/yup-01.mp3"),
    ),
];

pub fn bundled(name: AttentionSoundName) -> &'static str {
    match name {
        AttentionSoundName::Default | AttentionSoundName::Done => "bip-bop-01.mp3",
        AttentionSoundName::Question => "bip-bop-03.mp3",
        AttentionSoundName::Permission => "staplebops-06.mp3",
        AttentionSoundName::Error => "nope-03.mp3",
        AttentionSoundName::SubagentDone => "yup-01.mp3",
    }
}

/// Where a sound's bytes come from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    File(String),
    Bundled(&'static str),
}

pub fn candidates(name: AttentionSoundName, overrides: &AttentionSounds) -> Vec<Source> {
    let file = match name {
        AttentionSoundName::Default => &overrides.default,
        AttentionSoundName::Question => &overrides.question,
        AttentionSoundName::Permission => &overrides.permission,
        AttentionSoundName::Error => &overrides.error,
        AttentionSoundName::Done => &overrides.done,
        AttentionSoundName::SubagentDone => &overrides.subagent_done,
    };
    file.iter()
        .map(|file| Source::File(file.clone()))
        .chain([Source::Bundled(bundled(name))])
        .collect()
}

pub fn clamp_volume(volume: f64) -> f32 {
    if volume.is_finite() {
        volume.clamp(0.0, 1.0) as f32
    } else {
        0.0
    }
}

/// Where the engine's mix goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Output {
    Device,
    /// Nowhere until [`Audio::mix`] reads it.
    #[default]
    Mix,
}

#[derive(Default)]
pub struct Player {
    output: Cell<Output>,
    /// `None` inside once the engine failed to start.
    audio: OnceCell<Option<Audio>>,
    /// Each source is read and decoded once; `None` when that failed.
    sounds: RefCell<HashMap<Source, Option<Sound>>>,
}

impl Player {
    /// Chooses where sounds go. Call it before the first sound.
    pub fn set_output(&self, output: Output) {
        self.output.set(output);
    }

    /// The engine, once a sound created it.
    pub fn audio(&self) -> Option<&Audio> {
        self.audio.get().and_then(Option::as_ref)
    }

    /// `playSound`: plays the first candidate that loads and starts. Returns whether one plays.
    pub fn play(
        &self,
        context: &Context,
        name: AttentionSoundName,
        overrides: &AttentionSounds,
        volume: f32,
    ) -> bool {
        let Some(audio) = self.engine(context) else {
            return false;
        };
        candidates(name, overrides).into_iter().any(|source| {
            let Some(sound) = self.load(audio, source) else {
                return false;
            };
            let started = match self.output.get() {
                Output::Device => audio.start(),
                Output::Mix => audio.start_without_device(),
            };
            started
                .and_then(|()| audio.play(sound, volume))
                .inspect_err(|error| log::debug!("failed to play attention sound: {error}"))
                .is_ok()
        })
    }

    fn engine(&self, context: &Context) -> Option<&Audio> {
        self.audio
            .get_or_init(|| {
                Audio::new(context)
                    .inspect_err(|error| log::debug!("failed to create tui audio: {error}"))
                    .ok()
            })
            .as_ref()
    }

    fn load(&self, audio: &Audio, source: Source) -> Option<Sound> {
        if let Some(sound) = self.sounds.borrow().get(&source) {
            return *sound;
        }
        let bytes = match &source {
            Source::File(path) => std::fs::read(path).map_err(|error| error.to_string()),
            Source::Bundled(file) => Ok(BUNDLED
                .iter()
                .find(|(name, _)| name == file)
                .map_or_else(Vec::new, |(_, bytes)| bytes.to_vec())),
        };
        let sound = bytes
            .and_then(|bytes| audio.load(&bytes).map_err(|error| error.to_string()))
            .inspect_err(|error| log::debug!("failed to load tui sound {source:?}: {error}"))
            .ok();
        self.sounds.borrow_mut().insert(source, sound);
        sound
    }
}
