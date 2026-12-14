//! DSP operations on planar f32 audio: slicing, gain, fades, channels, silence detection.

/// Copy a frame range [start_f, end_f) from planar audio.
pub fn slice(planar: &[Vec<f32>], start_f: usize, end_f: usize) -> Vec<Vec<f32>> {
    let end = end_f.min(planar.first().map(|c| c.len()).unwrap_or(0));
    let start = start_f.min(end);
    planar.iter().map(|c| c[start..end].to_vec()).collect()
}

/// Multiply every sample by `factor`.
pub fn apply_gain(planar: &mut [Vec<f32>], factor: f32) {
    for ch in planar.iter_mut() {
        for s in ch.iter_mut() {
            *s *= factor;
        }
    }
}

/// Peak absolute amplitude across all channels.
pub fn peak_abs(planar: &[Vec<f32>]) -> f32 {
    planar
        .iter()
        .flat_map(|c| c.iter().map(|s| s.abs()))
        .fold(0.0f32, f32::max)
}

/// Peak in dBFS (0 dBFS = full scale); returns -inf equivalent as -240.0 for digital silence.
pub fn peak_dbfs(planar: &[Vec<f32>]) -> f64 {
    let p = peak_abs(planar) as f64;
    if p <= 0.0 {
        -240.0
    } else {
        20.0 * p.log10()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FadeCurve {
    Linear,
    Exp,
    Log,
}

impl FadeCurve {
    pub fn parse(s: &str) -> Result<FadeCurve, String> {
        match s {
            "linear" => Ok(FadeCurve::Linear),
            "exp" | "exponential" => Ok(FadeCurve::Exp),
            "log" | "logarithmic" => Ok(FadeCurve::Log),
            other => Err(format!(
                "invalid curve '{other}' (allowed: linear, exp, log)"
            )),
        }
    }
    #[inline]
    fn g(self, t: f32) -> f32 {
        match self {
            FadeCurve::Linear => t,
            FadeCurve::Exp => t * t,
            FadeCurve::Log => t.sqrt(),
        }
    }
}

/// Apply fade-in / fade-out (milliseconds). Zero duration = no fade on that edge.
pub fn fade(planar: &mut [Vec<f32>], sample_rate: u32, in_ms: f64, out_ms: f64, curve: FadeCurve) {
    let sr = sample_rate as f64;
    let in_frames = ((in_ms / 1000.0) * sr).round() as usize;
    let out_frames = ((out_ms / 1000.0) * sr).round() as usize;

    if in_frames > 0 {
        let n = in_frames.min(planar.first().map(|c| c.len()).unwrap_or(0));
        for f in 0..n {
            let g = curve.g(f as f32 / in_frames as f32);
            for ch in planar.iter_mut() {
                if f < ch.len() {
                    ch[f] *= g;
                }
            }
        }
    }
    if out_frames > 0 {
        let total = planar.first().map(|c| c.len()).unwrap_or(0);
        let start = total.saturating_sub(out_frames);
        for f in start..total {
            let t = (total - f) as f32 / out_frames as f32; // 1 -> 0 approaching EOF
            let g = curve.g(t.clamp(0.0, 1.0));
            for ch in planar.iter_mut() {
                if f < ch.len() {
                    ch[f] *= g;
                }
            }
        }
    }
}

/// Mix all channels down to mono (average).
pub fn mixdown(planar: &[Vec<f32>]) -> Vec<f32> {
    if planar.is_empty() {
        return Vec::new();
    }
    if planar.len() == 1 {
        return planar[0].clone();
    }
    let n = planar.iter().map(|c| c.len()).min().unwrap_or(0);
    let inv = 1.0 / planar.len() as f32;
    (0..n)
        .map(|i| planar.iter().map(|c| c[i]).sum::<f32>() * inv)
        .collect()
}

/// Adapt channel count: mono duplication, averaging mixdown, drop/duplicate extras.
pub fn adapt_channels(planar: &mut Vec<Vec<f32>>, target: usize) {
    let target = target.max(1);
    let from = planar.len();
    if from == target {
        return;
    }
    if target == 1 {
        let mono = mixdown(planar);
        *planar = vec![mono];
        return;
    }
    if from == 1 {
        let ch = planar[0].clone();
        *planar = vec![ch; target];
        return;
    }
    if target < from {
        planar.truncate(target);
        return;
    }
    // from > 1, target > from: duplicate the first two channels to fill.
    let l = planar[0].clone();
    let r = planar[1].clone();
    while planar.len() < target {
        if planar.len() % 2 == 0 {
            planar.push(l.clone());
        } else {
            planar.push(r.clone());
        }
    }
}

/// RMS of a window in dBFS (-240.0 for silence).
pub fn rms_dbfs(win: &[f32]) -> f64 {
    if win.is_empty() {
        return -240.0;
    }
    let sum: f64 = win.iter().map(|&s| (s as f64) * (s as f64)).sum();
    let rms = (sum / win.len() as f64).sqrt();
    if rms <= 1e-12 {
        -240.0
    } else {
        20.0 * rms.log10()
    }
}

/// Detect silent regions on a mono signal.
/// Returns (start_s, end_s) pairs strictly below `threshold_db` for at least `min_ms`.
pub fn silence_intervals(
    mono: &[f32],
    sample_rate: u32,
    threshold_db: f64,
    min_ms: f64,
) -> Vec<(f64, f64)> {
    let sr = sample_rate.max(1) as usize;
    let win = (sr / 100).max(1); // 10 ms windows
    let min_win = ((min_ms / 10.0).ceil() as usize).max(1);

    let mut intervals = Vec::new();
    let mut quiet_run: usize = 0;
    let mut quiet_start: usize = 0;
    for (wi, chunk) in mono.chunks(win).enumerate() {
        let below = rms_dbfs(chunk) < threshold_db;
        if below {
            if quiet_run == 0 {
                quiet_start = wi;
            }
            quiet_run += 1;
        } else {
            if quiet_run >= min_win {
                let s = quiet_start as f64 * win as f64 / sr as f64;
                let e = (quiet_start + quiet_run) as f64 * win as f64 / sr as f64;
                intervals.push((s, e));
            }
            quiet_run = 0;
        }
    }
    if quiet_run >= min_win {
        let s = quiet_start as f64 * win as f64 / sr as f64;
        let e = (quiet_start + quiet_run) as f64 * win as f64 / sr as f64;
        intervals.push((s, e));
    }
    intervals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_shapes() {
        assert!((FadeCurve::Linear.g(0.5) - 0.5).abs() < 1e-6);
        assert!((FadeCurve::Exp.g(0.5) - 0.25).abs() < 1e-6);
        assert!((FadeCurve::Log.g(0.25) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn silence_finds_gap() {
        let sr = 1000u32;
        let mut sig: Vec<f32> = Vec::new();
        for _ in 0..100 {
            sig.push(0.5); // 100 ms loud
        }
        for _ in 0..100 {
            sig.push(0.0); // 100 ms silence
        }
        for _ in 0..100 {
            sig.push(0.5);
        }
        let iv = silence_intervals(&sig, sr, -40.0, 50.0);
        assert_eq!(iv.len(), 1);
        assert!((iv[0].0 - 0.1).abs() < 0.02 && (iv[0].1 - 0.2).abs() < 0.02);
    }

    #[test]
    fn channel_adapt() {
        let mut p = vec![vec![1.0f32; 10]];
        adapt_channels(&mut p, 2);
        assert_eq!(p.len(), 2);
        adapt_channels(&mut p, 1);
        assert_eq!(p.len(), 1);
        assert!((p[0][0] - 1.0).abs() < 1e-6);
    }
}
