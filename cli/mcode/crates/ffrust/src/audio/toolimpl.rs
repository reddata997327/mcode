//! The nine ffrust tools: argument parsing, orchestration and JSON results.

use crate::audio::decode::{self, DecodedAudio};
use crate::audio::ops;
use crate::audio::resample;
use crate::audio::waveform::{self, WaveOpts};
use crate::audio::wavout::{self, WavBits};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

// ---------------- argument helpers ----------------

fn req_str(args: &Value, key: &str) -> Result<String, String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("missing required string argument '{key}'"))
}

fn req_array(args: &Value, key: &str) -> Result<Vec<String>, String> {
    match args.get(key) {
        Some(Value::Array(a)) if !a.is_empty() => Ok(a
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect()),
        Some(Value::Array(_)) => Err(format!(
            "argument '{key}' must be a non-empty array of paths"
        )),
        _ => Err(format!("missing required array argument '{key}'")),
    }
}

/// String or number argument, coerced to string (handy for bit_depth etc.).
fn opt_scalar_str(args: &Value, key: &str) -> Option<String> {
    match args.get(key) {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    }
}

fn opt_f64(args: &Value, key: &str) -> Result<Option<f64>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_f64()
            .map(Some)
            .ok_or_else(|| format!("argument '{key}' must be a number")),
    }
}

fn opt_u32(args: &Value, key: &str) -> Result<Option<u32>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_u64() {
            Some(n) if n <= u32::MAX as u64 => Ok(Some(n as u32)),
            _ => Err(format!("argument '{key}' must be a positive integer")),
        },
    }
}

fn ensure_parent(path: &Path) {
    if let Some(p) = path.parent() {
        if !p.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(p);
        }
    }
}

fn file_size(path: &Path) -> u64 {
    std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

fn fmt_hms(sec: f64) -> String {
    let s = sec.max(0.0);
    let h = (s / 3600.0).floor() as u32;
    let m = ((s / 60.0).floor() as u32) % 60;
    let ss = s - h as f64 * 3600.0 - m as f64 * 60.0;
    format!("{h:02}:{m:02}:{ss:06.3}")
}

fn layout_name(ch: usize) -> &'static str {
    match ch {
        1 => "mono",
        2 => "stereo",
        6 => "5.1",
        8 => "7.1",
        _ => "multichannel",
    }
}

// ---------------- output writing ----------------

enum OutFormat {
    Wav(WavBits),
    S16le,
    F32le,
}

fn parse_out_format(args: &Value) -> Result<OutFormat, String> {
    let fmt = opt_scalar_str(args, "format").unwrap_or_else(|| "wav".into());
    match fmt.to_ascii_lowercase().as_str() {
        "wav" | "wave" => {
            let bits = match opt_scalar_str(args, "bit_depth") {
                Some(s) => WavBits::parse(&s)?,
                None => WavBits::I16,
            };
            Ok(OutFormat::Wav(bits))
        }
        "s16le" | "pcm_s16le" | "raw16" => Ok(OutFormat::S16le),
        "f32le" | "pcm_f32le" | "raw32" => Ok(OutFormat::F32le),
        other => Err(format!(
            "invalid format '{other}' (allowed: wav, s16le, f32le)"
        )),
    }
}

fn write_output(path: &Path, planar: &[Vec<f32>], sr: u32, fmt: &OutFormat) -> Result<u64, String> {
    ensure_parent(path);
    match fmt {
        OutFormat::Wav(bits) => wavout::write_wav(path, planar, sr, *bits)?,
        OutFormat::S16le => wavout::write_raw(path, planar, false)?,
        OutFormat::F32le => wavout::write_raw(path, planar, true)?,
    }
    Ok(file_size(path))
}

fn describe_bits(fmt: &OutFormat) -> String {
    match fmt {
        OutFormat::Wav(b) => format!("wav_{}", b.name()),
        OutFormat::S16le => "s16le".into(),
        OutFormat::F32le => "f32le".into(),
    }
}

// ---------------- tools ----------------

/// audio_probe: fast metadata (full decode only when the container lacks a frame count).
pub fn probe(args: Value) -> Result<Value, String> {
    let input = req_str(&args, "input")?;
    let path = PathBuf::from(&input);
    let info = decode::probe(&path)?;
    let size = file_size(&path);
    let dur = info.duration_s();
    let kbps = if dur > 0.0 {
        size as f64 * 8.0 / dur / 1000.0
    } else {
        0.0
    };
    Ok(json!({
        "ok": true,
        "tool": "audio_probe",
        "file": { "path": input, "size_bytes": size },
        "container": info.container,
        "codec": info.codec,
        "sample_rate": info.sample_rate,
        "channels": info.channels,
        "channel_layout": layout_name(info.channels),
        "frames": info.frames,
        "duration_s": round3(dur),
        "duration_hms": fmt_hms(dur),
        "avg_bitrate_kbps": round1(kbps),
    }))
}

/// audio_convert: decode any supported input -> wav / raw pcm, optional resample.
pub fn convert(args: Value) -> Result<Value, String> {
    let input = req_str(&args, "input")?;
    let output = req_str(&args, "output")?;
    let fmt = parse_out_format(&args)?;
    let mut d = decode::decode(&PathBuf::from(&input))?;
    let src_sr = d.sample_rate;
    let mut did_resample = false;
    if let Some(target) = opt_u32(&args, "sample_rate")? {
        if target > 0 && target != d.sample_rate {
            let quality = opt_scalar_str(&args, "quality").unwrap_or_else(|| "best".into());
            resample::resample(&mut d.planar, d.sample_rate, target, &quality)?;
            d.sample_rate = target;
            did_resample = true;
        }
    }
    let size = write_output(&PathBuf::from(&output), &d.planar, d.sample_rate, &fmt)?;
    let dur = d.duration_s();
    Ok(json!({
        "ok": true,
        "tool": "audio_convert",
        "input": { "path": input, "container": d.container, "codec": d.codec,
                   "sample_rate": src_sr, "channels": d.channels, "duration_s": round3(dur) },
        "output": { "path": output, "size_bytes": size, "format": describe_bits(&fmt),
                    "sample_rate": d.sample_rate, "channels": d.channels,
                    "duration_s": round3(dur), "resampled": did_resample }
    }))
}

/// audio_trim: extract [start_s, end_s) into a new file.
pub fn trim(args: Value) -> Result<Value, String> {
    let input = req_str(&args, "input")?;
    let output = req_str(&args, "output")?;
    let fmt = parse_out_format(&args)?;
    let start_s = opt_f64(&args, "start_s")?.unwrap_or(0.0);
    if start_s < 0.0 {
        return Err("'start_s' must be >= 0".into());
    }
    let d = decode::decode(&PathBuf::from(&input))?;
    let total_s = d.duration_s();
    let end_s = opt_f64(&args, "end_s")?.unwrap_or(total_s);
    if end_s < start_s {
        return Err(format!(
            "'end_s' ({end_s}) must be >= 'start_s' ({start_s})"
        ));
    }
    let sr = d.sample_rate.max(1) as usize;
    let sf = ((start_s * sr as f64).round() as usize).min(d.frames);
    let ef = ((end_s * sr as f64).round() as usize).min(d.frames).max(sf);
    let out = ops::slice(&d.planar, sf, ef);
    let size = write_output(&PathBuf::from(&output), &out, d.sample_rate, &fmt)?;
    let out_dur = (ef - sf) as f64 / d.sample_rate as f64;
    Ok(json!({
        "ok": true,
        "tool": "audio_trim",
        "input": { "path": input, "duration_s": round3(total_s) },
        "range": { "start_s": round3(start_s), "end_s": round3(end_s), "duration_s": round3(out_dur) },
        "output": { "path": output, "size_bytes": size, "format": describe_bits(&fmt),
                    "sample_rate": d.sample_rate, "channels": d.channels,
                    "duration_s": round3(out_dur) }
    }))
}

/// audio_resample: change sample rate with sinc resampling.
pub fn resample_tool(args: Value) -> Result<Value, String> {
    let input = req_str(&args, "input")?;
    let output = req_str(&args, "output")?;
    let target = opt_u32(&args, "sample_rate")?
        .filter(|&v| v > 0)
        .ok_or("missing required integer argument 'sample_rate'")?;
    let quality = opt_scalar_str(&args, "quality").unwrap_or_else(|| "best".into());
    let fmt = parse_out_format(&args)?;
    let mut d = decode::decode(&PathBuf::from(&input))?;
    let src_sr = d.sample_rate;
    resample::resample(&mut d.planar, src_sr, target, &quality)?;
    d.sample_rate = target;
    let size = write_output(&PathBuf::from(&output), &d.planar, target, &fmt)?;
    let dur = d.duration_s();
    Ok(json!({
        "ok": true,
        "tool": "audio_resample",
        "input": { "path": input, "sample_rate": src_sr, "channels": d.channels },
        "output": { "path": output, "size_bytes": size, "format": describe_bits(&fmt),
                    "sample_rate": target, "channels": d.channels,
                    "duration_s": round3(dur), "quality": quality }
    }))
}

/// audio_volume: gain and/or peak normalization.
pub fn volume(args: Value) -> Result<Value, String> {
    let input = req_str(&args, "input")?;
    let output = req_str(&args, "output")?;
    let fmt = parse_out_format(&args)?;
    let gain_db = opt_f64(&args, "gain_db")?.unwrap_or(0.0);
    let norm_to = opt_f64(&args, "normalize_to_dbfs")?;
    let mut d = decode::decode(&PathBuf::from(&input))?;

    let peak_before = ops::peak_dbfs(&d.planar);
    let mut factor = 10f64.powf(gain_db / 20.0);
    let mut normalized = false;
    if let Some(target_dbfs) = norm_to {
        let peak = ops::peak_abs(&d.planar) as f64;
        if peak > 1e-9 {
            let norm_factor = 10f64.powf(target_dbfs / 20.0) / peak;
            factor *= norm_factor;
            normalized = true;
        }
    }
    ops::apply_gain(&mut d.planar, factor as f32);
    let peak_after = ops::peak_dbfs(&d.planar);
    let size = write_output(&PathBuf::from(&output), &d.planar, d.sample_rate, &fmt)?;
    Ok(json!({
        "ok": true,
        "tool": "audio_volume",
        "input": { "path": input, "duration_s": round3(d.duration_s()) },
        "applied": {
            "requested_gain_db": round1(gain_db),
            "applied_gain_db": round1(20.0 * factor.log10()),
            "peak_normalized": normalized,
            "normalize_to_dbfs": norm_to,
            "peak_before_dbfs": round1(peak_before),
            "peak_after_dbfs": round1(peak_after)
        },
        "output": { "path": output, "size_bytes": size, "format": describe_bits(&fmt) }
    }))
}

/// audio_fade: fade-in / fade-out.
pub fn fade(args: Value) -> Result<Value, String> {
    let input = req_str(&args, "input")?;
    let output = req_str(&args, "output")?;
    let fmt = parse_out_format(&args)?;
    let in_ms = opt_f64(&args, "fade_in_ms")?.unwrap_or(0.0);
    let out_ms = opt_f64(&args, "fade_out_ms")?.unwrap_or(0.0);
    if in_ms < 0.0 || out_ms < 0.0 {
        return Err("fade durations must be >= 0".into());
    }
    let curve_s = opt_scalar_str(&args, "curve").unwrap_or_else(|| "linear".into());
    let curve = ops::FadeCurve::parse(&curve_s)?;
    let mut d = decode::decode(&PathBuf::from(&input))?;
    ops::fade(&mut d.planar, d.sample_rate, in_ms, out_ms, curve);
    let size = write_output(&PathBuf::from(&output), &d.planar, d.sample_rate, &fmt)?;
    Ok(json!({
        "ok": true,
        "tool": "audio_fade",
        "input": { "path": input, "duration_s": round3(d.duration_s()) },
        "applied": { "fade_in_ms": in_ms, "fade_out_ms": out_ms, "curve": curve_s },
        "output": { "path": output, "size_bytes": size, "format": describe_bits(&fmt),
                    "duration_s": round3(d.duration_s()) }
    }))
}

/// audio_waveform: render waveform PNG.
pub fn waveform(args: Value) -> Result<Value, String> {
    let input = req_str(&args, "input")?;
    let output = req_str(&args, "output")?;
    let width = opt_u32(&args, "width")?.unwrap_or(1600).clamp(64, 8192);
    let height = opt_u32(&args, "height")?.unwrap_or(320).clamp(64, 8192);
    let mode = opt_scalar_str(&args, "mode").unwrap_or_else(|| "stack".into());
    if mode != "stack" && mode != "mix" {
        return Err(format!("invalid mode '{mode}' (allowed: stack, mix)"));
    }
    let color = |k: &str, def: &str| -> Result<[u8; 3], String> {
        match opt_scalar_str(&args, k) {
            Some(s) => waveform::parse_hex_color(&s),
            None => waveform::parse_hex_color(def),
        }
    };
    let opts = WaveOpts {
        width,
        height,
        bg: color("bg", "#0f1115")?,
        wave: color("wave", "#22c55e")?,
        rms: color("rms", "#15803d")?,
        grid: color("grid", "#262b33")?,
        mode: mode.clone(),
    };
    ensure_parent(&PathBuf::from(&output));
    let d = decode::decode(&PathBuf::from(&input))?;
    waveform::render(&PathBuf::from(&output), &d.planar, &opts)?;
    Ok(json!({
        "ok": true,
        "tool": "audio_waveform",
        "input": { "path": input, "duration_s": round3(d.duration_s()),
                   "sample_rate": d.sample_rate, "channels": d.channels },
        "output": { "path": output, "size_bytes": file_size(Path::new(&output)),
                    "width": width, "height": height, "mode": mode, "image_format": "png" }
    }))
}

/// audio_silence_detect: list silent regions.
pub fn silence_detect(args: Value) -> Result<Value, String> {
    let input = req_str(&args, "input")?;
    let threshold_db = opt_f64(&args, "threshold_db")?.unwrap_or(-35.0);
    let min_ms = opt_f64(&args, "min_silence_ms")?.unwrap_or(300.0);
    let d = decode::decode(&PathBuf::from(&input))?;
    let mono = ops::mixdown(&d.planar);
    let ivs = ops::silence_intervals(&mono, d.sample_rate, threshold_db, min_ms);
    let total: f64 = ivs.iter().map(|(s, e)| e - s).sum();
    let intervals: Vec<Value> = ivs
        .iter()
        .map(|(s, e)| {
            json!({ "start_s": round3(*s), "end_s": round3(*e),
                    "duration_s": round3(e - s) })
        })
        .collect();
    Ok(json!({
        "ok": true,
        "tool": "audio_silence_detect",
        "file": { "path": input, "duration_s": round3(d.duration_s()) },
        "params": { "threshold_db": threshold_db, "min_silence_ms": min_ms },
        "silence_count": intervals.len(),
        "total_silence_s": round3(total),
        "intervals": intervals
    }))
}

/// audio_concat: join files, adapting to the FIRST file's sample rate + channels.
pub fn concat(args: Value) -> Result<Value, String> {
    let inputs = req_array(&args, "inputs")?;
    let output = req_str(&args, "output")?;
    let fmt = parse_out_format(&args)?;

    let mut decoded_all: Vec<DecodedAudio> = Vec::with_capacity(inputs.len());
    for p in &inputs {
        decoded_all.push(decode::decode(&PathBuf::from(p))?);
    }
    let first = &decoded_all[0];
    let target_sr = first.sample_rate;
    let target_ch = first.channels;

    let mut merged: Vec<Vec<f32>> = vec![Vec::new(); target_ch];
    let mut per_input: Vec<Value> = Vec::with_capacity(inputs.len());
    for (d, path) in decoded_all.iter().zip(inputs.iter()) {
        let mut planar = d.planar.clone();
        let mut resampled = false;
        let mut adapted = false;
        if d.sample_rate != target_sr {
            resample::resample(&mut planar, d.sample_rate, target_sr, "best")?;
            resampled = true;
        }
        if planar.len() != target_ch {
            ops::adapt_channels(&mut planar, target_ch);
            adapted = true;
        }
        for (ci, ch) in planar.into_iter().enumerate() {
            merged[ci].extend_from_slice(&ch);
        }
        per_input.push(json!({
            "path": path,
            "codec": d.codec,
            "container": d.container,
            "source_sample_rate": d.sample_rate,
            "source_channels": d.channels,
            "duration_s": round3(d.duration_s()),
            "resampled": resampled,
            "channel_adapted": adapted
        }));
    }

    let frames = merged.first().map(|c| c.len()).unwrap_or(0);
    let total_dur = frames as f64 / target_sr as f64;
    let size = write_output(&PathBuf::from(&output), &merged, target_sr, &fmt)?;
    Ok(json!({
        "ok": true,
        "tool": "audio_concat",
        "inputs": per_input,
        "output": { "path": output, "size_bytes": size, "format": describe_bits(&fmt),
                    "sample_rate": target_sr, "channels": target_ch,
                    "duration_s": round3(total_dur) }
    }))
}
