//! The native audio toolset: the `ffrust` crate's nine `audio_*` tools.
//!
//! The server is std-only and does not link the decoder stack; each call runs the `ffrust`
//! binary (`ffrust call <tool> <json>`) and returns its JSON result, the same way the `remix`
//! tool runs the chain binary. The schemas come from the crate's registry
//! (`ffrust tools --openai`) and sit beside this file, one JSON document per tool.

use crate::json::{self, J};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The nine tools, in the order the crate lists them.
pub const TOOL_NAMES: [&str; 9] = [
    "audio_probe",
    "audio_convert",
    "audio_trim",
    "audio_resample",
    "audio_volume",
    "audio_fade",
    "audio_waveform",
    "audio_silence_detect",
    "audio_concat",
];

/// One tool: the name, the description the model reads, and the OpenAI parameter schema.
struct Tool {
    name: &'static str,
    description: &'static str,
    schema: &'static str,
}

const TOOLS: &[Tool] = &[
    Tool {
        name: "audio_probe",
        description: "Inspect an audio file and return metadata as JSON: container format, \
                      codec, sample rate (Hz), channel count and layout, duration in seconds and \
                      h:m:s, total sample frames, and average bitrate. Inputs: wav (pcm/adpcm), \
                      mp3, flac, ogg/vorbis, m4a/mp4 (aac/alac), aiff, mkv/webm audio.",
        schema: include_str!("ffrust/tools/audio_probe.json"),
    },
    Tool {
        name: "audio_convert",
        description: "Convert/transcode audio to WAV (16/24/32-bit int or 32-bit float) or raw \
                      headerless PCM (s16le, f32le). Optionally resample to a target sample rate \
                      with high-quality sinc resampling. Parent directories of the output path \
                      are created automatically.",
        schema: include_str!("ffrust/tools/audio_convert.json"),
    },
    Tool {
        name: "audio_trim",
        description: "Extract a time range from an audio file into a new file (decode, slice, \
                      write WAV/PCM - lossless with respect to decoded audio). Times are in \
                      seconds; omit end_s to cut to the end of file.",
        schema: include_str!("ffrust/tools/audio_trim.json"),
    },
    Tool {
        name: "audio_resample",
        description: "Change an audio file's sample rate (e.g. 44100 -> 16000) using high- \
                      quality sinc resampling. Output is written as WAV or raw PCM.",
        schema: include_str!("ffrust/tools/audio_resample.json"),
    },
    Tool {
        name: "audio_volume",
        description: "Adjust loudness: apply a gain in dB and/or peak-normalize to a target dBFS \
                      level (e.g. -1.5). Output is written as WAV or raw PCM.",
        schema: include_str!("ffrust/tools/audio_volume.json"),
    },
    Tool {
        name: "audio_fade",
        description: "Add fade-in and/or fade-out to an audio file. Durations in milliseconds; \
                      curve: linear, exp (quadratic) or log (square-root).",
        schema: include_str!("ffrust/tools/audio_fade.json"),
    },
    Tool {
        name: "audio_waveform",
        description: "Render a waveform image (PNG) of an audio file. mode 'stack' draws one \
                      lane per channel, 'mix' merges all channels into one lane. Each column \
                      shows peak amplitude and RMS.",
        schema: include_str!("ffrust/tools/audio_waveform.json"),
    },
    Tool {
        name: "audio_silence_detect",
        description: "Find silent regions in an audio file. Returns a JSON list of intervals \
                      {start_s, end_s, duration_s} whose 10 ms-window RMS stays below \
                      threshold_db for at least min_silence_ms, plus total silence duration.",
        schema: include_str!("ffrust/tools/audio_silence_detect.json"),
    },
    Tool {
        name: "audio_concat",
        description: "Join multiple audio files end-to-end into one file. The sample rate and \
                      channel count of the FIRST file define the output; other inputs are \
                      automatically resampled and channel-adapted (mono duplication / mixdown).",
        schema: include_str!("ffrust/tools/audio_concat.json"),
    },
];

/// The description of `name`, for the tool catalog.
pub fn description(name: &str) -> Option<&'static str> {
    find(name).map(|tool| tool.description)
}

/// The OpenAI parameter schema of `name`: an object with `type`, `properties` and `required`.
pub fn params(name: &str) -> Option<J> {
    json::parse(find(name)?.schema).ok()
}

/// Runs one tool as `ffrust call <name> <args-json>` and returns its JSON result.
pub fn dispatch(name: &str, args: &J, directory: &str) -> Result<String, String> {
    let directory = if Path::new(directory).is_dir() {
        directory
    } else {
        "."
    };
    let binary = binary(directory).ok_or_else(|| {
        "the `ffrust` binary was not found. Build it with `cargo build -p ffrust` (the binary is \
         target/release/ffrust) or set FFRUST_BIN to its path."
            .to_string()
    })?;
    let child = Command::new(&binary)
        .arg("call")
        .arg(name)
        .arg(args.to_string())
        .current_dir(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run {}: {error}", binary.display()))?;
    let output = child
        .wait_with_output()
        .map_err(|error| format!("{} failed: {error}", binary.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if output.status.success() {
        return Ok(stdout);
    }
    let detail = if stderr.is_empty() { stdout } else { stderr };
    Err(format!("{name}: {detail}"))
}

fn find(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.name == name)
}

/// Locates the `ffrust` binary: `FFRUST_BIN`, the project's `target/{release,debug}/ffrust`, the
/// mcode bin dir, then `ffrust` on `PATH`.
fn binary(directory: &str) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("FFRUST_BIN") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let exe = if cfg!(windows) {
        "ffrust.exe"
    } else {
        "ffrust"
    };
    for base in [Path::new(directory), Path::new(".")] {
        for profile in ["release", "debug"] {
            let candidate = base.join("target").join(profile).join(exe);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let installed = PathBuf::from(home).join(".mcode").join("bin").join(exe);
        if installed.is_file() {
            return Some(installed);
        }
    }
    let dirs = std::env::var_os("PATH")?;
    std::env::split_paths(&dirs)
        .map(|dir| dir.join(exe))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_tool_has_a_description_and_a_schema() {
        assert_eq!(super::TOOL_NAMES.len(), super::TOOLS.len());
        for name in super::TOOL_NAMES {
            let tool = super::find(name).unwrap_or_else(|| panic!("{name} missing"));
            assert!(!tool.description.is_empty(), "{name} has no description");
            let params = super::params(name).unwrap_or_else(|| panic!("{name} schema"));
            assert_eq!(
                params.get("type").and_then(|value| value.as_str()),
                Some("object"),
                "{name} schema is not an object"
            );
            assert!(
                params.get("properties").is_some(),
                "{name} schema has no properties"
            );
        }
    }

    #[test]
    fn unknown_tools_have_no_schema() {
        assert!(super::params("audio_nope").is_none());
        assert!(super::description("audio_nope").is_none());
    }
}
