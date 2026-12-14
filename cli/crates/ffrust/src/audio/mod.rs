//! ffrust audio engine: decode -> process -> write. 100% pure Rust, no C links.

pub mod decode;
pub mod ops;
pub mod resample;
pub mod toolimpl;
pub mod waveform;
pub mod wavout;

use serde_json::Value;

/// Dispatch a tool call (used by both the MCP server and the CLI).
pub fn call(name: &str, args: Value) -> Result<Value, String> {
    match name {
        "audio_probe" => toolimpl::probe(args),
        "audio_convert" => toolimpl::convert(args),
        "audio_trim" => toolimpl::trim(args),
        "audio_resample" => toolimpl::resample_tool(args),
        "audio_volume" => toolimpl::volume(args),
        "audio_fade" => toolimpl::fade(args),
        "audio_waveform" => toolimpl::waveform(args),
        "audio_silence_detect" => toolimpl::silence_detect(args),
        "audio_concat" => toolimpl::concat(args),
        other => Err(format!(
            "unknown tool '{other}'. Available: audio_probe, audio_convert, audio_trim, \
             audio_resample, audio_volume, audio_fade, audio_waveform, audio_silence_detect, \
             audio_concat"
        )),
    }
}
