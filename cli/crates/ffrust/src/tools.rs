//! The tool registry: name, description and JSON Schema per tool.
//!
//! `ffrust tools` prints it for a human; `ffrust tools --openai` prints the same registry as an
//! OpenAI function-calling array. The server generates its native tool schemas from that output.

use serde_json::{json, Value};

pub struct ToolDef {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: Value,
}

pub fn registry() -> Vec<ToolDef> {
    vec![
        ToolDef {
            name: "audio_probe",
            description: "Inspect an audio file and return metadata as JSON: container format, \
                codec, sample rate (Hz), channel count and layout, duration in seconds and h:m:s, \
                total sample frames, and average bitrate. Inputs: wav (pcm/adpcm), mp3, flac, \
                ogg/vorbis, m4a/mp4 (aac/alac), aiff, mkv/webm audio.",
            schema: json!({
                "type": "object",
                "properties": {
                    "input": {
                        "type": "string",
                        "description": "Path to the audio file to inspect."
                    }
                },
                "required": ["input"],
                "additionalProperties": false
            }),
        },
        ToolDef {
            name: "audio_convert",
            description:
                "Convert/transcode audio to WAV (16/24/32-bit int or 32-bit float) or raw \
                headerless PCM (s16le, f32le). Optionally resample to a target sample rate with \
                high-quality sinc resampling. Parent directories of the output path are created \
                automatically.",
            schema: json!({
                "type": "object",
                "properties": {
                    "input":  { "type": "string", "description": "Path to the source audio file." },
                    "output": { "type": "string", "description": "Path for the converted output file." },
                    "format": { "type": "string", "enum": ["wav", "s16le", "f32le"],
                                "description": "Output format (default wav)." },
                    "bit_depth": { "type": "string", "enum": ["16", "24", "32", "f32"],
                                   "description": "WAV sample format (default 16)." },
                    "sample_rate": { "type": "integer",
                                     "description": "Optional target sample rate in Hz (e.g. 16000). Omit to keep source rate." },
                    "quality": { "type": "string", "enum": ["fast", "best"],
                                 "description": "Resampler quality (default best)." }
                },
                "required": ["input", "output"],
                "additionalProperties": false
            }),
        },
        ToolDef {
            name: "audio_trim",
            description: "Extract a time range from an audio file into a new file (decode, slice, \
                write WAV/PCM - lossless with respect to decoded audio). Times are in seconds; \
                omit end_s to cut to the end of file.",
            schema: json!({
                "type": "object",
                "properties": {
                    "input":  { "type": "string", "description": "Path to the source audio file." },
                    "output": { "type": "string", "description": "Path for the extracted output file." },
                    "start_s": { "type": "number", "description": "Range start in seconds (default 0)." },
                    "end_s":   { "type": "number", "description": "Range end in seconds (default: end of file)." },
                    "format":    { "type": "string", "enum": ["wav", "s16le", "f32le"],
                                   "description": "Output format (default wav)." },
                    "bit_depth": { "type": "string", "enum": ["16", "24", "32", "f32"],
                                   "description": "WAV sample format (default 16)." }
                },
                "required": ["input", "output"],
                "additionalProperties": false
            }),
        },
        ToolDef {
            name: "audio_resample",
            description: "Change an audio file's sample rate (e.g. 44100 -> 16000) using \
                high-quality sinc resampling. Output is written as WAV or raw PCM.",
            schema: json!({
                "type": "object",
                "properties": {
                    "input":  { "type": "string", "description": "Path to the source audio file." },
                    "output": { "type": "string", "description": "Path for the resampled output file." },
                    "sample_rate": { "type": "integer", "description": "Target sample rate in Hz (required, e.g. 16000)." },
                    "quality": { "type": "string", "enum": ["fast", "best"],
                                 "description": "Resampler quality (default best)." },
                    "format":    { "type": "string", "enum": ["wav", "s16le", "f32le"],
                                   "description": "Output format (default wav)." },
                    "bit_depth": { "type": "string", "enum": ["16", "24", "32", "f32"],
                                   "description": "WAV sample format (default 16)." }
                },
                "required": ["input", "output", "sample_rate"],
                "additionalProperties": false
            }),
        },
        ToolDef {
            name: "audio_volume",
            description: "Adjust loudness: apply a gain in dB and/or peak-normalize to a target \
                dBFS level (e.g. -1.5). Output is written as WAV or raw PCM.",
            schema: json!({
                "type": "object",
                "properties": {
                    "input":  { "type": "string", "description": "Path to the source audio file." },
                    "output": { "type": "string", "description": "Path for the output file." },
                    "gain_db": { "type": "number",
                                 "description": "Gain in decibels, e.g. -6 or 3.5 (default 0)." },
                    "normalize_to_dbfs": { "type": "number",
                                           "description": "Peak-normalize to this dBFS level, e.g. -1.5. Combined multiplicatively with gain_db." },
                    "format":    { "type": "string", "enum": ["wav", "s16le", "f32le"],
                                   "description": "Output format (default wav)." },
                    "bit_depth": { "type": "string", "enum": ["16", "24", "32", "f32"],
                                   "description": "WAV sample format (default 16)." }
                },
                "required": ["input", "output"],
                "additionalProperties": false
            }),
        },
        ToolDef {
            name: "audio_fade",
            description: "Add fade-in and/or fade-out to an audio file. Durations in \
                milliseconds; curve: linear, exp (quadratic) or log (square-root).",
            schema: json!({
                "type": "object",
                "properties": {
                    "input":  { "type": "string", "description": "Path to the source audio file." },
                    "output": { "type": "string", "description": "Path for the output file." },
                    "fade_in_ms":  { "type": "number", "description": "Fade-in duration in ms (default 0 = none)." },
                    "fade_out_ms": { "type": "number", "description": "Fade-out duration in ms (default 0 = none)." },
                    "curve": { "type": "string", "enum": ["linear", "exp", "log"],
                               "description": "Fade shape (default linear)." },
                    "format":    { "type": "string", "enum": ["wav", "s16le", "f32le"],
                                   "description": "Output format (default wav)." },
                    "bit_depth": { "type": "string", "enum": ["16", "24", "32", "f32"],
                                   "description": "WAV sample format (default 16)." }
                },
                "required": ["input", "output"],
                "additionalProperties": false
            }),
        },
        ToolDef {
            name: "audio_waveform",
            description: "Render a waveform image (PNG) of an audio file. mode 'stack' draws one \
                lane per channel, 'mix' merges all channels into one lane. Each column shows \
                peak amplitude and RMS.",
            schema: json!({
                "type": "object",
                "properties": {
                    "input":  { "type": "string", "description": "Path to the source audio file." },
                    "output": { "type": "string", "description": "Path for the PNG image." },
                    "width":  { "type": "integer", "description": "Image width in pixels (default 1600, min 64)." },
                    "height": { "type": "integer", "description": "Image height in pixels (default 320, min 64)." },
                    "mode":   { "type": "string", "enum": ["stack", "mix"],
                                "description": "Lane layout (default stack)." },
                    "bg":   { "type": "string", "description": "Background color #rrggbb (default #0f1115)." },
                    "wave": { "type": "string", "description": "Peak waveform color (default #22c55e)." },
                    "rms":  { "type": "string", "description": "RMS overlay color (default #15803d)." },
                    "grid": { "type": "string", "description": "Grid line color (default #262b33)." }
                },
                "required": ["input", "output"],
                "additionalProperties": false
            }),
        },
        ToolDef {
            name: "audio_silence_detect",
            description: "Find silent regions in an audio file. Returns a JSON list of intervals \
                {start_s, end_s, duration_s} whose 10 ms-window RMS stays below threshold_db for \
                at least min_silence_ms, plus total silence duration.",
            schema: json!({
                "type": "object",
                "properties": {
                    "input": { "type": "string", "description": "Path to the audio file to scan." },
                    "threshold_db": { "type": "number",
                                      "description": "RMS threshold in dBFS (default -35)." },
                    "min_silence_ms": { "type": "number",
                                        "description": "Minimum silence duration in ms (default 300)." }
                },
                "required": ["input"],
                "additionalProperties": false
            }),
        },
        ToolDef {
            name: "audio_concat",
            description: "Join multiple audio files end-to-end into one file. The sample rate and \
                channel count of the FIRST file define the output; other inputs are automatically \
                resampled and channel-adapted (mono duplication / mixdown).",
            schema: json!({
                "type": "object",
                "properties": {
                    "inputs": { "type": "array", "items": { "type": "string" }, "minItems": 1,
                                "description": "Ordered list of audio file paths to concatenate." },
                    "output": { "type": "string", "description": "Path for the merged output file." },
                    "format":    { "type": "string", "enum": ["wav", "s16le", "f32le"],
                                   "description": "Output format (default wav)." },
                    "bit_depth": { "type": "string", "enum": ["16", "24", "32", "f32"],
                                   "description": "WAV sample format (default 16)." }
                },
                "required": ["inputs", "output"],
                "additionalProperties": false
            }),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::registry;

    #[test]
    fn every_tool_is_well_formed() {
        let tools = registry();
        assert_eq!(tools.len(), 9, "the registry is nine tools");
        for tool in &tools {
            assert!(
                tool.name.starts_with("audio_"),
                "{} is not an audio tool",
                tool.name
            );
            assert!(
                !tool.description.is_empty(),
                "{} has no description",
                tool.name
            );
            assert_eq!(
                tool.schema.get("type").and_then(|value| value.as_str()),
                Some("object"),
                "{} schema is not an object",
                tool.name
            );
            assert!(
                tool.schema.get("properties").is_some(),
                "{} schema has no properties",
                tool.name
            );
        }
        let mut names: Vec<&str> = tools.iter().map(|tool| tool.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), tools.len(), "duplicate tool names");
    }
}
