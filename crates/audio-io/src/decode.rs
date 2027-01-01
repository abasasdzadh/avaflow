//! symphonia 0.6-based decode: any supported container/codec → mono f32 @ 16 kHz.
//! Opus (Ogg/WebM/MP4) comes from the pure-Rust `symphonia-opus` plugin
//! registered at `Tier::Fallback` so a first-party decoder supersedes it.

use std::path::Path;

use symphonia::core::audio::{Audio, AudioBuffer, GenericAudioBufferRef};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::codecs::registry::CodecRegistry;
use symphonia::core::common::Tier;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia_opus::OpusDecoder;

use crate::resample::resample_to_16k;
use crate::{AudioError, Pcm16k};

/// Decoded + fully converted audio.
#[derive(Debug, Clone)]
pub struct DecodedAudio {
    pub pcm: Pcm16k,
    /// Original sample rate of the source.
    pub source_sample_rate: u32,
    pub source_channels: usize,
}

/// Decode a media file → 16 kHz mono `f32` PCM. All in-memory, no temp files.
pub fn decode_to_16k_mono(path: &Path) -> Result<DecodedAudio, AudioError> {
    let src = std::fs::File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(src), Default::default());
    decode_mss(mss, path.extension().and_then(|e| e.to_str()))
}

/// Decode from bytes (mobile share-intent / web upload paths).
pub fn decode_to_16k_mono_streamed(
    bytes: Vec<u8>,
    hint_ext: Option<&str>,
) -> Result<DecodedAudio, AudioError> {
    let mss = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)), Default::default());
    decode_mss(mss, hint_ext)
}

fn codec_registry() -> CodecRegistry {
    let mut registry = CodecRegistry::new();
    symphonia::default::register_enabled_codecs(&mut registry);
    // Pure-Rust Opus at Fallback tier: superseded automatically by a
    // first-party symphonia Opus decoder if one lands.
    registry.register_audio_decoder_at_tier::<OpusDecoder>(Tier::Fallback);
    registry
}

fn decode_mss(mss: MediaSourceStream<'_>, ext: Option<&str>) -> Result<DecodedAudio, AudioError> {
    let mut hint = Hint::new();
    if let Some(e) = ext {
        hint.with_extension(e);
    }
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| AudioError::Media(format!("probe failed: {e}")))?;

    // First audio track.
    let (track_id, audio_params) = format
        .tracks()
        .iter()
        .find_map(|t| {
            let p = t.codec_params.as_ref()?;
            p.audio().map(|a| (t.id, a.clone()))
        })
        .ok_or_else(|| AudioError::Media("no audio track".into()))?;

    let mut decoder = codec_registry()
        .make_audio_decoder(&audio_params, &AudioDecoderOptions::default())
        .map_err(|e| AudioError::Media(format!("decoder init: {e}")))?;

    let mut mono: Vec<f32> = Vec::new();
    let mut src_rate = audio_params.sample_rate.unwrap_or(48_000);
    let mut src_channels = audio_params.channels.map(|c| c.count()).unwrap_or(1);

    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(SymphoniaError::IoError(ref e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break
            }
            Err(SymphoniaError::ResetRequired) => break,
            Err(e) => return Err(AudioError::Media(format!("packet: {e}"))),
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buf) => {
                let (rate, channels, data) = to_mono_f32(&buf);
                src_rate = rate;
                src_channels = channels;
                mono.extend_from_slice(&data);
            }
            Err(SymphoniaError::DecodeError(e)) => {
                log_skip(e);
                continue;
            }
            Err(e) => return Err(AudioError::Media(format!("decode: {e}"))),
        }
    }

    let samples = resample_to_16k(&mono, src_rate)?;
    Ok(DecodedAudio {
        pcm: Pcm16k { samples },
        source_sample_rate: src_rate,
        source_channels: src_channels,
    })
}

fn log_skip(e: &str) {
    if std::env::var("AVAFLOW_DEBUG").as_deref() == Ok("1") {
        eprintln!("audio-io: skipped corrupt frame: {e}");
    }
}

/// Fold any generic buffer down to mono f32 (channel-averaged).
/// Returns (rate, channels, samples).
fn to_mono_f32(buf: &GenericAudioBufferRef<'_>) -> (u32, usize, Vec<f32>) {
    macro_rules! fold {
        ($b:expr, $conv:expr) => {{
            let b: &AudioBuffer<_> = $b;
            let spec = b.spec();
            let rate = spec.rate();
            let channels = spec.channels().count();
            let frames = b.frames();
            let n = frames * channels;
            let k = channels as f32;
            let mut mono = Vec::with_capacity(frames);
            // Plane-based buffers: average across planes per frame.
            let planes: Vec<Option<&[_]>> = (0..channels).map(|i| b.plane(i)).collect();
            for f in 0..frames {
                let mut sum = 0.0f32;
                for p in &planes {
                    if let Some(s) = p {
                        sum += $conv(s[f]);
                    }
                }
                mono.push(if channels > 0 { sum / k } else { 0.0 });
            }
            let _ = n;
            (rate, channels, mono)
        }};
    }
    match buf {
        GenericAudioBufferRef::U8(b) => fold!(b, |s: u8| s as f32 / 128.0),
        GenericAudioBufferRef::U16(b) => fold!(b, |s: u16| s as f32 / 32768.0),
        GenericAudioBufferRef::U24(b) => {
            fold!(b, |s: symphonia::core::audio::sample::u24| s.inner() as f32
                / 8_388_608.0)
        }
        GenericAudioBufferRef::U32(b) => fold!(b, |s: u32| s as f32 / 2_147_483_648.0),
        GenericAudioBufferRef::S8(b) => fold!(b, |s: i8| s as f32 / 128.0),
        GenericAudioBufferRef::S16(b) => fold!(b, |s: i16| s as f32 / 32768.0),
        GenericAudioBufferRef::S24(b) => {
            fold!(b, |s: symphonia::core::audio::sample::i24| s.inner() as f32
                / 8_388_608.0)
        }
        GenericAudioBufferRef::S32(b) => fold!(b, |s: i32| s as f32 / 2_147_483_648.0),
        GenericAudioBufferRef::F32(b) => fold!(b, |s: f32| s),
        GenericAudioBufferRef::F64(b) => fold!(b, |s: f64| s as f32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal 16-bit PCM WAV (sine sweep) fully in memory.
    pub fn make_wav(samples: &[i16], sample_rate: u32, channels: u16) -> Vec<u8> {
        let data_len = (samples.len() * 2) as u32;
        let mut v = Vec::with_capacity(44 + data_len as usize);
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(36 + data_len).to_le_bytes());
        v.extend_from_slice(b"WAVE");
        v.extend_from_slice(b"fmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes()); // PCM
        v.extend_from_slice(&channels.to_le_bytes());
        v.extend_from_slice(&sample_rate.to_le_bytes());
        v.extend_from_slice(&(sample_rate * channels as u32 * 2).to_le_bytes()); // byte rate
        v.extend_from_slice(&(channels * 2).to_le_bytes()); // block align
        v.extend_from_slice(&16u16.to_le_bytes()); // bits
        v.extend_from_slice(b"data");
        v.extend_from_slice(&data_len.to_le_bytes());
        for s in samples {
            v.extend_from_slice(&s.to_le_bytes());
        }
        v
    }

    pub fn sine(freq: f32, seconds: f32, rate: u32) -> Vec<i16> {
        let n = (seconds * rate as f32) as usize;
        (0..n)
            .map(|i| {
                ((2.0 * std::f32::consts::PI * freq * i as f32 / rate as f32).sin() * 30000.0)
                    as i16
            })
            .collect()
    }

    #[test]
    fn decodes_stereo_48k_wav_to_mono_16k() {
        let rate = 48_000u32;
        // 440 Hz on left, 880 Hz on right → mono ≈ mixed sine.
        let left: Vec<i16> = sine(440.0, 1.0, rate);
        let right: Vec<i16> = sine(880.0, 1.0, rate);
        let inter: Vec<i16> = left
            .iter()
            .zip(right.iter())
            .flat_map(|(l, r)| [*l, *r])
            .collect();
        let wav = make_wav(&inter, rate, 2);
        let out = decode_to_16k_mono_streamed(wav, Some("wav")).unwrap();
        assert_eq!(
            out.pcm.samples.len(),
            16_000,
            "1 s → 16000 samples, got {}",
            out.pcm.samples.len()
        );
        assert_eq!(out.source_sample_rate, 48_000);
        assert_eq!(out.source_channels, 2);
        assert!(out.pcm.samples.iter().all(|s| s.abs() <= 1.0));
    }

    #[test]
    fn decodes_44k_mono_wav() {
        let wav = make_wav(&sine(200.0, 0.5, 44_100), 44_100, 1);
        let out = decode_to_16k_mono_streamed(wav, Some("wav")).unwrap();
        let expect = ((0.5f64) * 16_000.0).round() as usize;
        assert!(
            (out.pcm.samples.len() as i64 - expect as i64).abs() <= 64,
            "len={}",
            out.pcm.samples.len()
        );
    }

    #[test]
    fn garbage_fails_cleanly() {
        let bytes = b"this is definitely not audio".to_vec();
        assert!(decode_to_16k_mono_streamed(bytes, Some("wav")).is_err());
    }

    #[test]
    fn empty_file_fails() {
        assert!(decode_to_16k_mono_streamed(Vec::new(), Some("wav")).is_err());
    }
}
