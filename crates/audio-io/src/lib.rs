//! `audio-io` — every byte of audio entering AvaFlow becomes
//! **mono `f32` PCM @ 16 kHz in [-1.0, 1.0]**.
//!
//! * [`decode`] — pure-Rust media decode via `symphonia`: MP3, WAV, FLAC,
//!   OGG/Vorbis, Opus, M4A/AAC, MKV, WEBM. **No external ffmpeg required.**
//! * [`resample`] — high-quality async sinc resampling via `rubato`.
//! * `capture` feature — microphone capture via `cpal`.

#[cfg(feature = "capture")]
pub mod capture;
pub mod decode;
pub mod resample;

pub use decode::{decode_to_16k_mono, decode_to_16k_mono_streamed, DecodedAudio};
pub use resample::resample_to_16k;

/// The canonical audio format all AvaFlow stages exchange.
#[derive(Debug, Clone, PartialEq)]
pub struct Pcm16k {
    /// Mono samples in [-1, 1].
    pub samples: Vec<f32>,
}

impl Pcm16k {
    pub fn duration_seconds(&self) -> f32 {
        self.samples.len() as f32 / 16_000.0
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("unsupported or malformed media: {0}")]
    Media(String),
    #[error("resample error: {0}")]
    Resample(String),
    #[error("capture error: {0}")]
    Capture(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_math() {
        let pcm = Pcm16k {
            samples: vec![0.0; 16_000 * 2],
        };
        assert!((pcm.duration_seconds() - 2.0).abs() < 1e-6);
    }
}
