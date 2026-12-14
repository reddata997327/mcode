//! Audio decoding via symphonia (pure Rust).
//!
//! Decodes an input file fully into planar f32 samples (per-channel vectors).

use std::fs::File;
use std::path::Path;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{
    CodecType, DecoderOptions, CODEC_TYPE_AAC, CODEC_TYPE_ADPCM_IMA_WAV, CODEC_TYPE_ADPCM_MS,
    CODEC_TYPE_ALAC, CODEC_TYPE_FLAC, CODEC_TYPE_MP3, CODEC_TYPE_NULL, CODEC_TYPE_OPUS,
    CODEC_TYPE_PCM_F32BE, CODEC_TYPE_PCM_F32LE, CODEC_TYPE_PCM_F64BE, CODEC_TYPE_PCM_F64LE,
    CODEC_TYPE_PCM_S16BE, CODEC_TYPE_PCM_S16LE, CODEC_TYPE_PCM_S24BE, CODEC_TYPE_PCM_S24LE,
    CODEC_TYPE_PCM_S32BE, CODEC_TYPE_PCM_S32LE, CODEC_TYPE_PCM_U8, CODEC_TYPE_VORBIS,
};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::{Hint, ProbeResult};

/// Fully decoded audio, planar layout: `planar[channel][frame]`, values in [-1.0, 1.0].
pub struct DecodedAudio {
    pub planar: Vec<Vec<f32>>,
    pub sample_rate: u32,
    pub channels: usize,
    pub frames: usize,
    pub codec: String,
    pub container: String,
}

impl DecodedAudio {
    pub fn duration_s(&self) -> f64 {
        // Prefer the live buffer length (post-resample/post-slice) when available.
        let frames = self
            .planar
            .first()
            .map(|c| c.len())
            .filter(|&n| n > 0)
            .unwrap_or(self.frames);
        if self.sample_rate == 0 {
            0.0
        } else {
            frames as f64 / self.sample_rate as f64
        }
    }
}

/// Sniff the container format from the first bytes, falling back to the extension.
pub fn sniff_container(path: &Path) -> String {
    let mut magic = [0u8; 12];
    let n = std::fs::File::open(path)
        .and_then(|mut f| std::io::Read::read(&mut f, &mut magic))
        .unwrap_or(0);
    let m = &magic[..n];
    if m.len() >= 12 && &m[0..4] == b"RIFF" && &m[8..12] == b"WAVE" {
        return "wav".into();
    }
    if m.len() >= 4 && &m[0..4] == b"OggS" {
        return "ogg".into();
    }
    if m.len() >= 4 && &m[0..4] == b"fLaC" {
        return "flac".into();
    }
    if m.len() >= 3 && &m[0..3] == b"ID3" {
        return "mp3".into();
    }
    if m.len() >= 8 && &m[4..8] == b"ftyp" {
        return "mp4/m4a".into();
    }
    if m.len() >= 4 && &m[0..4] == b"FORM" {
        return "aiff".into();
    }
    if m.len() >= 4 && m[0] == 0x1A && m[1] == 0x45 && m[2] == 0xDF && m[3] == 0xA3 {
        return "matroska/webm".into();
    }
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "wav" | "wave" => "wav".into(),
        "mp3" => "mp3".into(),
        "flac" => "flac".into(),
        "ogg" | "oga" | "opus" => "ogg".into(),
        "m4a" | "mp4" | "aac" => "mp4/m4a".into(),
        "aiff" | "aif" => "aiff".into(),
        "mkv" | "webm" => "matroska/webm".into(),
        _ => "unknown".into(),
    }
}

/// Human-readable codec name for a symphonia codec id.
pub fn codec_name(c: CodecType) -> String {
    if c == CODEC_TYPE_MP3 {
        "mp3"
    } else if c == CODEC_TYPE_FLAC {
        "flac"
    } else if c == CODEC_TYPE_VORBIS {
        "vorbis"
    } else if c == CODEC_TYPE_AAC {
        "aac"
    } else if c == CODEC_TYPE_ALAC {
        "alac"
    } else if c == CODEC_TYPE_OPUS {
        "opus"
    } else if c == CODEC_TYPE_PCM_S16LE {
        "pcm_s16le"
    } else if c == CODEC_TYPE_PCM_S24LE {
        "pcm_s24le"
    } else if c == CODEC_TYPE_PCM_S32LE {
        "pcm_s32le"
    } else if c == CODEC_TYPE_PCM_F32LE {
        "pcm_f32le"
    } else if c == CODEC_TYPE_PCM_F64LE {
        "pcm_f64le"
    } else if c == CODEC_TYPE_PCM_S16BE {
        "pcm_s16be"
    } else if c == CODEC_TYPE_PCM_S24BE {
        "pcm_s24be"
    } else if c == CODEC_TYPE_PCM_S32BE {
        "pcm_s32be"
    } else if c == CODEC_TYPE_PCM_F32BE {
        "pcm_f32be"
    } else if c == CODEC_TYPE_PCM_F64BE {
        "pcm_f64be"
    } else if c == CODEC_TYPE_PCM_U8 {
        "pcm_u8"
    } else if c == CODEC_TYPE_ADPCM_MS {
        "adpcm_ms"
    } else if c == CODEC_TYPE_ADPCM_IMA_WAV {
        "adpcm_ima_wav"
    } else {
        "unknown"
    }
    .to_string()
}

/// Open + probe a media file, returning the format reader and the first audio track info.
pub(crate) fn open_reader(
    path: &Path,
) -> Result<
    (
        Box<dyn symphonia::core::formats::FormatReader>,
        u32,
        CodecType,
        Option<u32>,
        Option<usize>,
    ),
    String,
> {
    let file = File::open(path).map_err(|e| format!("cannot open '{}': {e}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed: ProbeResult = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| {
            format!(
                "unsupported or corrupt media file '{}': {e} (supported inputs: \
                 wav/pcm, mp3, flac, ogg/vorbis, m4a/mp4-aac, aiff, mkv/webm-audio)",
                path.display()
            )
        })?;
    let format = probed.format;
    // Grab what we need from the track while borrowed, then hand the reader back out.
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| format!("no audio track found in '{}'", path.display()))?;
    let track_id = track.id;
    let codec = track.codec_params.codec;
    let sample_rate = track.codec_params.sample_rate;
    let channels = track.codec_params.channels.map(|c| c.count());
    Ok((format, track_id, codec, sample_rate, channels))
}

/// Decode the whole file to planar f32 samples.
pub fn decode(path: &Path) -> Result<DecodedAudio, String> {
    let container = sniff_container(path);
    let (mut format, track_id, codec, sample_rate_hint, channels_hint) = open_reader(path)?;

    let mut decoder = symphonia::default::get_codecs()
        .make(
            &format
                .tracks()
                .iter()
                .find(|t| t.id == track_id)
                .ok_or("audio track vanished")?
                .codec_params,
            &DecoderOptions::default(),
        )
        .map_err(|e| {
            format!(
                "cannot create decoder for codec '{}': {e}",
                codec_name(codec)
            )
        })?;

    let channels = channels_hint.unwrap_or(2).max(1);
    let mut planar: Vec<Vec<f32>> = vec![Vec::new(); channels];
    let mut frames_total: usize = 0;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof
                    || e.kind() == std::io::ErrorKind::Other =>
            {
                break; // normal end of stream
            }
            Err(SymphoniaError::ResetRequired) => break,
            Err(e) => return Err(format!("demux error: {e}")),
        };
        if packet.track_id() != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(decoded) => {
                let mut sbuf =
                    SampleBuffer::<f32>::new(decoded.capacity() as u64, decoded.spec().clone());
                sbuf.copy_interleaved_ref(decoded);
                let interleaved = sbuf.samples();
                let n = interleaved.len() / channels;
                for (ci, chdata) in planar.iter_mut().enumerate() {
                    chdata.extend(interleaved.iter().skip(ci).step_by(channels).copied());
                }
                frames_total += n;
            }
            Err(SymphoniaError::DecodeError(_)) => continue, // skip damaged packet
            Err(e) => return Err(format!("decode error: {e}")),
        }
    }

    // Trim any trailing partial frame produced by rounding in the interleaved copy.
    for ch in planar.iter_mut() {
        ch.truncate(frames_total);
    }

    let sample_rate = sample_rate_hint.unwrap_or(48000);
    Ok(DecodedAudio {
        planar,
        sample_rate,
        channels,
        frames: frames_total,
        codec: codec_name(codec),
        container,
    })
}

/// Quick metadata-only probe: uses container-reported frame counts when available.
/// Falls back to a full decode (accurate) when the container lacks a frame count.
pub fn probe(path: &Path) -> Result<DecodedAudio, String> {
    let container = sniff_container(path);
    let (format, track_id, codec, sample_rate_hint, channels_hint) = open_reader(path)?;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.id == track_id)
        .ok_or("audio track vanished")?;
    let n_frames = track.codec_params.n_frames;
    let sample_rate = sample_rate_hint.unwrap_or(0);
    let channels = channels_hint.unwrap_or(0);

    if let Some(nf) = n_frames {
        if nf > 0 && sample_rate > 0 && channels > 0 {
            // Fast path: container already knows the sample count.
            return Ok(DecodedAudio {
                planar: Vec::new(),
                sample_rate,
                channels,
                frames: nf as usize,
                codec: codec_name(codec),
                container,
            });
        }
    }
    // Slow path: decode to count frames precisely (also fills samples).
    let mut full = decode(path)?;
    if full.sample_rate == 0 {
        full.sample_rate = sample_rate_hint.unwrap_or(48000);
    }
    if full.codec == "unknown" {
        full.codec = codec_name(codec);
    }
    full.container = container;
    Ok(full)
}
