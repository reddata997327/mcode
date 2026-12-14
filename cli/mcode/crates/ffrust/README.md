# ffrust

A pure-Rust audio toolkit: decode, inspect, trim, resample, gain, fade, render a waveform, detect
silence, and join files. No C dependencies, no ffmpeg.

## Build

```bash
cargo build --release -p ffrust     # target/release/ffrust
```

## Use

```bash
ffrust --help
ffrust tools                           # the nine tools, with descriptions and schemas
ffrust tools --openai                  # the same registry as OpenAI function-calling JSON
ffrust call audio_probe '{"input":"take.wav"}'
ffrust call audio_convert '{"input":"take.wav","output":"out/16k.wav","sample_rate":16000}'
ffrust call audio_trim '{"input":"take.wav","start_s":0.5,"end_s":1.2,"output":"cut.wav"}'
ffrust call audio_waveform '{"input":"cut.wav","output":"wave.png","width":1600,"height":320}'
```

Every tool takes one JSON object and returns one JSON object. Output directories are created
automatically.

## Formats

- **Reads:** wav (PCM/ADPCM), mp3, flac, ogg/vorbis, m4a/mp4 (AAC/ALAC), aiff, mkv/webm audio.
- **Writes:** WAV (16/24/32-bit integer, or 32-bit float with `bit_depth: "f32"`) and raw headerless
  PCM (`s16le`, `f32le`). There is no lossy encoder — write WAV and encode elsewhere if needed.

## Layout

```
src/main.rs        exit-code wrapper
src/cli.rs         call / tools / --help / --version
src/tools.rs       the registry: name, description, JSON Schema per tool
src/audio/         decode (symphonia), ops (trim/gain/fade/concat), resample (rubato),
                   waveform (png), wavout (hound), toolimpl (argument parsing + dispatch)
```

## License

MIT. See `LICENSE`.
