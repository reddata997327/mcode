//! Sample-rate conversion via rubato's sinc resampler (pure Rust).

use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};

/// Resample planar audio in place from `from` Hz to `to` Hz.
/// quality: "best" (512-tap cubic sinc) or "fast" (128-tap linear sinc).
pub fn resample(
    planar: &mut Vec<Vec<f32>>,
    from: u32,
    to: u32,
    quality: &str,
) -> Result<(), String> {
    if planar.is_empty() || from == to {
        return Ok(());
    }
    if from == 0 || to == 0 {
        return Err(format!("invalid sample rates: from={from}, to={to}"));
    }
    let channels = planar.len();
    let in_len = planar[0].len();
    if in_len == 0 {
        return Ok(());
    }
    let ratio = to as f64 / from as f64;

    let (sinc_len, oversampling_factor, interp) = match quality {
        "fast" => (128usize, 128usize, SincInterpolationType::Linear),
        _ => (512, 512, SincInterpolationType::Cubic),
    };
    let params = SincInterpolationParameters {
        sinc_len,
        f_cutoff: 0.95,
        oversampling_factor,
        interpolation: interp,
        window: WindowFunction::BlackmanHarris2,
    };
    let chunk: usize = 8192;
    let mut rs = SincFixedIn::<f32>::new(ratio, 1.0, params, chunk, channels)
        .map_err(|e| format!("resampler init failed: {e}"))?;

    let mut out: Vec<Vec<f32>> = vec![Vec::new(); channels];
    let mut pos: usize = 0;
    while pos < in_len {
        let take = chunk.min(in_len - pos);
        let block: Vec<Vec<f32>> = planar
            .iter()
            .map(|c| {
                let mut v = c[pos..pos + take].to_vec();
                v.resize(chunk, 0.0); // zero-pad partial final chunk
                v
            })
            .collect();
        let processed = rs
            .process(&block, None)
            .map_err(|e| format!("resample failed: {e}"))?;
        for (ci, p) in processed.iter().enumerate() {
            out[ci].extend_from_slice(p);
        }
        pos += take;
    }
    // Trim to the mathematically expected output length (removes zero-pad tail).
    let expected = ((in_len as f64) * ratio).round() as usize;
    for c in out.iter_mut() {
        if c.len() > expected {
            c.truncate(expected);
        }
    }
    *planar = out;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resample_keeps_duration() {
        // 1 s of 440 Hz sine at 44100 -> 16000
        let sr = 44100u32;
        let n = sr as usize;
        let mut planar = vec![Vec::with_capacity(n)];
        for i in 0..n {
            let t = i as f32 / sr as f32;
            planar[0].push((2.0 * std::f32::consts::PI * 440.0 * t).sin() * 0.8);
        }
        resample(&mut planar, sr, 16000, "fast").unwrap();
        let want = (n as f64 * 16000.0 / 44100.0).round() as usize;
        assert!((planar[0].len() as i64 - want as i64).abs() <= 2);
        // peak should survive roughly intact
        let peak = planar[0].iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        assert!(peak > 0.6 && peak <= 1.0, "peak={peak}");
    }

    #[test]
    fn same_rate_is_noop() {
        let mut planar = vec![vec![0.1f32; 100]];
        resample(&mut planar, 44100, 44100, "best").unwrap();
        assert_eq!(planar[0].len(), 100);
    }
}
