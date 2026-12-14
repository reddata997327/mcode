//! Waveform PNG renderer: peak/rms columns drawn as pixels, encoded with the `png` crate.

use std::io::BufWriter;
use std::path::Path;

pub struct WaveOpts {
    pub width: u32,
    pub height: u32,
    pub bg: [u8; 3],
    pub wave: [u8; 3],
    pub rms: [u8; 3],
    pub grid: [u8; 3],
    pub mode: String, // "stack" | "mix"
}

pub fn parse_hex_color(s: &str) -> Result<[u8; 3], String> {
    let t = s.trim().trim_start_matches('#');
    if t.len() != 6 {
        return Err(format!("invalid color '{s}' (expected #rrggbb)"));
    }
    let v = u32::from_str_radix(t, 16).map_err(|_| format!("invalid color '{s}'"))?;
    Ok([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

#[inline]
fn put(buf: &mut [u8], w: usize, h: usize, x: usize, y: usize, c: [u8; 3]) {
    if x < w && y < h {
        let o = (y * w + x) * 3;
        buf[o] = c[0];
        buf[o + 1] = c[1];
        buf[o + 2] = c[2];
    }
}

/// Render the waveform of planar audio to a PNG file.
pub fn render(path: &Path, planar: &[Vec<f32>], opts: &WaveOpts) -> Result<(), String> {
    let width = opts.width.max(64);
    let height = opts.height.max(64);

    let lanes_data: Vec<Vec<f32>> = if opts.mode == "mix" || planar.len() == 1 {
        vec![crate::audio::ops::mixdown(planar)]
    } else {
        planar.to_vec()
    };
    let lanes = lanes_data.len();
    let lane_h = (height / lanes as u32).max(16);
    let height = lane_h * lanes as u32; // fit lanes exactly
    let w = width as usize;
    let h = height as usize;

    let mut buf = vec![0u8; w * h * 3];
    // background fill
    for px in buf.chunks_exact_mut(3) {
        px[0] = opts.bg[0];
        px[1] = opts.bg[1];
        px[2] = opts.bg[2];
    }

    let frames = lanes_data.iter().map(|c| c.len()).max().unwrap_or(0);
    if frames == 0 {
        return Err("no audio data to render".into());
    }

    for (li, data) in lanes_data.iter().enumerate() {
        let y0 = li * lane_h as usize;
        let lane_end = y0 + lane_h as usize;
        let mid = y0 + lane_h as usize / 2;
        let amp = (lane_h as usize / 2).saturating_sub(3).max(1);
        // horizontal center line
        for x in 0..w {
            put(&mut buf, w, h, x, mid, opts.grid);
        }
        // vertical grid at 1/4, 2/4, 3/4
        for q in 1..4usize {
            let gx = w * q / 4;
            for y in y0..lane_end {
                put(&mut buf, w, h, gx, y, opts.grid);
            }
        }
        // waveform columns: peak min/max + rms
        let cols = w;
        for x in 0..cols {
            let f0 = x * frames / cols;
            let f1 = ((x + 1) * frames / cols).max(f0 + 1);
            let f1 = f1.min(frames);
            let f0 = f0.min(f1.saturating_sub(1));
            let seg = &data[f0..f1];
            if seg.is_empty() {
                continue;
            }
            let mut minv = 1.0f32;
            let mut maxv = -1.0f32;
            let mut sum = 0.0f64;
            for &s in seg {
                minv = minv.min(s);
                maxv = maxv.max(s);
                sum += (s as f64) * (s as f64);
            }
            let rms = (sum / seg.len() as f64).sqrt() as f32;
            let top = (mid as f32 - maxv * amp as f32).round() as i64;
            let bot = (mid as f32 - minv * amp as f32).round() as i64;
            let top = top.max(y0 as i64).min(lane_end as i64 - 1);
            let bot = bot.max(y0 as i64).min(lane_end as i64 - 1);
            for y in top..=bot {
                put(&mut buf, w, h, x, y as usize, opts.wave);
            }
            let rt = (mid as f32 - rms * amp as f32).round() as i64;
            let rb = (mid as f32 + rms * amp as f32).round() as i64;
            let rt = rt.max(y0 as i64).min(lane_end as i64 - 1);
            let rb = rb.max(y0 as i64).min(lane_end as i64 - 1);
            for y in rt..=rb {
                put(&mut buf, w, h, x, y as usize, opts.rms);
            }
        }
    }

    let file = std::fs::File::create(path)
        .map_err(|e| format!("cannot create '{}': {e}", path.display()))?;
    let mut enc = png::Encoder::new(BufWriter::new(file), width, height);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc
        .write_header()
        .map_err(|e| format!("png header failed: {e}"))?;
    writer
        .write_image_data(&buf)
        .map_err(|e| format!("png write failed: {e}"))?;
    Ok(())
}
