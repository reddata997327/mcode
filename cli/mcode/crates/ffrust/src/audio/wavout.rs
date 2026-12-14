//! Output writers: WAV (via hound) and raw PCM (s16le / f32le). All pure Rust.

use hound::{SampleFormat, WavSpec, WavWriter};
use std::io::BufWriter;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WavBits {
    I16,
    I24,
    I32,
    F32,
}

impl WavBits {
    pub fn parse(s: &str) -> Result<WavBits, String> {
        match s {
            "16" => Ok(WavBits::I16),
            "24" => Ok(WavBits::I24),
            "32" => Ok(WavBits::I32),
            "f32" | "float" | "f32le" => Ok(WavBits::F32),
            other => Err(format!(
                "invalid bit_depth '{other}' (allowed: 16, 24, 32, f32)"
            )),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            WavBits::I16 => "s16",
            WavBits::I24 => "s24",
            WavBits::I32 => "s32",
            WavBits::F32 => "f32",
        }
    }
}

fn clamp_f32(x: f32) -> f32 {
    x.clamp(-1.0, 1.0)
}

/// Interleave planar samples and write a WAV file.
pub fn write_wav(
    path: &Path,
    planar: &[Vec<f32>],
    sample_rate: u32,
    bits: WavBits,
) -> Result<(), String> {
    let channels = planar.len().max(1) as u16;
    let frames = planar.first().map(|c| c.len()).unwrap_or(0);
    let (bps, fmt) = match bits {
        WavBits::I16 => (16u16, SampleFormat::Int),
        WavBits::I24 => (24, SampleFormat::Int),
        WavBits::I32 => (32, SampleFormat::Int),
        WavBits::F32 => (32, SampleFormat::Float),
    };
    let spec = WavSpec {
        channels,
        sample_rate,
        bits_per_sample: bps,
        sample_format: fmt,
    };
    let mut writer = WavWriter::create(path, spec)
        .map_err(|e| format!("cannot create '{}': {e}", path.display()))?;

    for f in 0..frames {
        for c in 0..planar.len() {
            let s = clamp_f32(planar[c][f]);
            let res: Result<(), hound::Error> = match bits {
                WavBits::I16 => writer.write_sample((s * 32767.0).round() as i16),
                WavBits::I24 => writer.write_sample((s * 8_388_607.0).round() as i32),
                WavBits::I32 => writer.write_sample((s * 2_147_483_647.0).round() as i32),
                WavBits::F32 => writer.write_sample(s),
            };
            res.map_err(|e| format!("wav write failed: {e}"))?;
        }
    }
    writer
        .finalize()
        .map_err(|e| format!("wav finalize failed: {e}"))?;
    Ok(())
}

/// Write raw (headerless) little-endian PCM: s16le or f32le.
pub fn write_raw(path: &Path, planar: &[Vec<f32>], float: bool) -> Result<(), String> {
    use std::io::Write;
    let file = std::fs::File::create(path)
        .map_err(|e| format!("cannot create '{}': {e}", path.display()))?;
    let mut w = BufWriter::new(file);
    let channels = planar.len();
    let frames = planar.first().map(|c| c.len()).unwrap_or(0);
    for f in 0..frames {
        for c in 0..channels {
            let s = clamp_f32(planar[c][f]);
            if float {
                w.write_all(&s.to_le_bytes())
                    .map_err(|e| format!("raw write failed: {e}"))?;
            } else {
                let v = (s * 32767.0).round() as i16;
                w.write_all(&v.to_le_bytes())
                    .map_err(|e| format!("raw write failed: {e}"))?;
            }
        }
    }
    w.flush().map_err(|e| format!("raw write failed: {e}"))?;
    Ok(())
}
