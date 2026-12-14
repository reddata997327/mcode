use skill::*;

pub fn skill() -> Skill {
    Skill {
        name: "ffrust",
        summary: "The pure-Rust audio toolkit: probe, convert, trim, resample, gain, fade, waveform, concat.",
        dir: "mcode/skills/media/ffrust",
        ops: &[
            Op { name: "tools", summary: "List the audio tools and their JSON schemas.", usage: "tools", run: |_| run(&["tools"]) },
            Op { name: "call", summary: "Run one audio tool with a JSON argument object.", usage: "call <audio_tool> '<json>'", run: call },
            Op { name: "probe", summary: "Duration, codec, channels, sample rate.", usage: "probe <file>", run: probe },
        ],
    }
}

fn binary() -> Result<String, String> {
    for candidate in ["ffrust", "~/.local/bin/ffrust", "~/.mcode/bin/ffrust"] {
        let expanded = candidate.replace('~', &home().display().to_string());
        if have(&expanded) {
            return Ok(expanded);
        }
    }
    Err("ffrust is not installed (cargo build --release -p ffrust && scripts/install-local.sh)".into())
}

fn run(args: &[&str]) -> Result<String, String> {
    sh_ok(&binary()?, args)
}

fn call(args: &Args) -> Result<String, String> {
    let tool = args.require(0, "a tool name")?;
    let json = args.require(1, "a JSON argument object")?;
    run(&["call", tool, json])
}

fn probe(args: &Args) -> Result<String, String> {
    let file = args.require(0, "a file")?;
    run(&["call", "audio_probe", &format!("{{\"path\":{}}}", jstr(file))])
}


/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = "# ffrust — the audio toolset\n\n`ffrust` is the workspace crate `crates/ffrust` (package `ffrust`, binary `ffrust`). Its nine\n`audio_*` operations are reached through the native `audio` tool (not an MCP server): pass `action`\nset to the operation and its arguments in `args`, for example\n`{\"action\": \"audio_convert\", \"args\": {\"input\": \"take.wav\", \"output\": \"out/16k.wav\", \"sample_rate\": 16000}}`.\n`{\"action\": \"help\", \"tool\": \"audio_convert\"}` prints one operation's arguments.\n\n```\naudio_probe        audio_convert      audio_trim\naudio_resample     audio_volume       audio_fade\naudio_waveform     audio_silence_detect   audio_concat\n```\n\nThe parameters come from the crate's own registry; `references/tools.md` is the generated table. The\nserver runs `ffrust call <tool> <json>` for each call, so the same binary answers in a shell when you\nwant a quick loop:\n\n```bash\nffrust call audio_probe '{\"input\":\"take.wav\"}'\nffrust call audio_convert '{\"input\":\"take.wav\",\"output\":\"out/16k.wav\",\"sample_rate\":16000}'\nffrust call audio_waveform '{\"input\":\"take.wav\",\"output\":\"wave.png\",\"width\":1600,\"height\":320}'\n```\n\nIf a call fails with \"the `ffrust` binary was not found\", build it (`cargo build -p ffrust`, the\nbinary is `target/release/ffrust`) or set `FFRUST_BIN` to its path. `~/.mcode/bin/ffrust` and\n`ffrust` on `PATH` are checked too.\n\n## What it reads and writes\n\n- **Reads:** wav (PCM/ADPCM), mp3, flac, ogg/vorbis, m4a/mp4 (AAC/ALAC), aiff, mkv/webm audio.\n- **Writes:** WAV (16/24/32-bit integer, or 32-bit float with `bit_depth: \"f32\"`) and raw headerless PCM\n  (`s16le`, `f32le`). Parent directories of an output path are created automatically.\n- There is no lossy encoder: the toolkit never writes mp3/aac/ogg. To deliver a lossy file, write WAV and\n  hand it to a platform that encodes on upload.\n\n## Pick the tool by the question\n\n| You need | Tool |\n| --- | --- |\n| format, codec, rate, channels, duration, bitrate of a file | `audio_probe` |\n| one file to another container/bit depth, optionally resampled | `audio_convert` |\n| a time range cut out of a file | `audio_trim` |\n| a specific sample rate (e.g. 44.1k → 16k for speech) | `audio_resample` |\n| louder/quieter, or peak-normalized to a level | `audio_volume` |\n| fade in / fade out | `audio_fade` |\n| a PNG waveform for a thumbnail, a review, or evidence | `audio_waveform` |\n| where the silent parts are, for cutting | `audio_silence_detect` |\n| several files joined end to end | `audio_concat` |\n\n## The rules that keep the output right\n\n1. **Probe first, always.** `audio_probe` before any edit: the sample rate and channel count decide what\n   the other tools do, and the duration decides whether a trim range is even valid.\n2. **Every tool writes a file; none edits in place.** Pass `output` (or `inputs` + `output` for concat) and\n   keep the source untouched. Choose `*.wav` (or `*.s16le` for headerless data) as the extension, matching\n   `format`.\n3. **Trim and resample before loudness.** Cutting or rate-converting after gain/normalize changes the peaks\n   the normalization measured. Order: probe → trim → resample → volume/fade → concat.\n4. **Concat is format-driven by the first file.** The first input's rate and channel count define the\n   result; the rest are resampled and channel-adapted (mono duplicated, or mixed down). Probe every input\n   first and order them deliberately.\n5. **Silence detection is the cut helper.** `audio_silence_detect` returns intervals; trim on the gaps\n   rather than guessing times by ear. The defaults (RMS below −35 dBFS for 300 ms) suit speech; raise\n   `threshold_db` for music.\n6. **Waveform is a rendered artifact, not an analysis.** It shows peak + RMS per lane for a human. Use\n   `mode: \"stack\"` for multi-channel (one lane per channel) and `\"mix\"` for a single mixed lane.\n7. **All paths are file paths on this machine**, resolved against the session directory when relative.\n   Quote nothing — pass the path as the string value.\n8. **ffmpeg is for containers, not for the edit.** When the source is a video and you need the audio\n   track, `bash` + `ffmpeg -vn` extracts it; then the nine tools do the work on the WAV.\n\n## Recipes\n\n**Speech clip for a model or a phone system** (mono 16 kHz, normalized, trimmed to the spoken part):\n\n1. `audio_probe` the file.\n2. `audio_silence_detect` with defaults; take the first and last non-silent interval.\n3. `audio_trim` that range → `clip.wav`.\n4. `audio_resample` to 16000 → `clip16k.wav`.\n5. `audio_volume` with `normalize_to_dbfs: -1.5`.\n6. `audio_probe` the result to confirm rate, channels and duration.\n\n**Join a podcast's segments:**\n\n1. Probe each segment; note rate and channels.\n2. Order them; `audio_concat` with `inputs: [...]` and `output: \"episode.wav\"`.\n3. `audio_volume` the joined file with `normalize_to_dbfs: -1.0`.\n4. `audio_waveform` for the episode art if the target needs an image.\n\n**Loopable UI sound:**\n\n1. `audio_trim` the loop body.\n2. `audio_fade` with a short `fade_in_ms`/`fade_out_ms` (5–20 ms) so the seam does not click.\n3. `audio_probe` to verify the duration matches the design.\n\n**Evidence from a recording** (the video-making discipline):\n\n1. `audio_probe` for the truth about the file (container, codec, duration).\n2. `audio_waveform` → a PNG that shows where the speech is, for the report.\n3. `audio_silence_detect` → the intervals, attached with `roma-evidence`.\n4. `audio_trim` the segment of interest, `audio_convert` to `s16le` if a tool downstream needs raw PCM.\n\n## Errors you will see\n\n- `unsupported file version` / `invalid header signature` — the file is not the container its extension\n  claims, or it is truncated. Probe it; do not retry the edit.\n- `the ffrust binary was not found` — build it (`cargo build -p ffrust`) or set `FFRUST_BIN`.\n- A trim range past the end is clamped by the toolkit; a range that starts past the end fails. Check\n  `duration_s` from the probe.\n- `ffrust call` exits non-zero with a one-line message; the tool result carries that message verbatim, so\n  read it before changing the arguments.";
