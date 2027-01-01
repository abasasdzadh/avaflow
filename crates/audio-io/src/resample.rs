//! High-quality resampling to 16 kHz via `rubato` (async sinc).

use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};

use crate::AudioError;

pub const TARGET_RATE: u32 = 16_000;

/// Resample mono `f32` to 16 kHz. Passthrough when already 16 kHz.
pub fn resample_to_16k(input: &[f32], from_rate: u32) -> Result<Vec<f32>, AudioError> {
    if from_rate == TARGET_RATE || input.is_empty() {
        return Ok(input.to_vec());
    }
    if from_rate == 0 {
        return Err(AudioError::Resample("source rate is 0".into()));
    }

    let chunk = 4096usize;
    let params = SincInterpolationParameters {
        sinc_len: 256,
        f_cutoff: 0.95,
        oversampling_factor: 128,
        interpolation: SincInterpolationType::Cubic,
        window: WindowFunction::BlackmanHarris,
    };
    let mut resampler = SincFixedIn::<f32>::new(
        TARGET_RATE as f64 / from_rate as f64,
        2.0, // max relative ratio
        params,
        chunk,
        1, // mono
    )
    .map_err(|e| AudioError::Resample(e.to_string()))?;

    let expected = ((input.len() as f64) * TARGET_RATE as f64 / from_rate as f64).round() as usize;
    let mut out = Vec::with_capacity(expected + 64);
    let mut pos = 0usize;

    while pos + chunk <= input.len() {
        let frames = &input[pos..pos + chunk];
        let mut out_buf: Vec<Vec<f32>> = resampler.output_buffer_allocate(true);
        let (_in_used, out_frames) = resampler
            .process_into_buffer(&[frames], &mut out_buf, None)
            .map_err(|e| AudioError::Resample(e.to_string()))?;
        if let Some(ch) = out_buf.first() {
            out.extend_from_slice(&ch[..out_frames]);
        }
        pos += chunk;
    }
    if pos < input.len() {
        // Final partial chunk (zero-padded internally by process_partial).
        let rem = input[pos..].to_vec();
        let out_buf = resampler
            .process_partial(Some(&[rem]), None)
            .map_err(|e| AudioError::Resample(e.to_string()))?;
        if let Some(ch) = out_buf.first() {
            out.extend_from_slice(ch);
        }
    }

    // Trim overshoot from zero-padding of the final chunk.
    out.truncate(expected);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(freq: f32, seconds: f32, rate: u32) -> Vec<f32> {
        let n = (seconds * rate as f32) as usize;
        (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * freq * i as f32 / rate as f32).sin())
            .collect()
    }

    fn zero_crossings(s: &[f32]) -> usize {
        s.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count()
    }

    #[test]
    fn passthrough_at_16k() {
        let x = sine(100.0, 1.0, 16_000);
        let y = resample_to_16k(&x, 16_000).unwrap();
        assert_eq!(x, y);
    }

    #[test]
    fn empty_is_empty() {
        assert!(resample_to_16k(&[], 44_100).unwrap().is_empty());
    }

    #[test]
    fn downsampling_preserves_frequency() {
        // 440 Hz @ 48 kHz → 440 Hz @ 16 kHz ⇒ ~440 zero crossings in 1 s.
        let x = sine(440.0, 1.0, 48_000);
        let y = resample_to_16k(&x, 48_000).unwrap();
        assert_eq!(y.len(), 16_000, "got {}", y.len());
        let zc = zero_crossings(&y);
        assert!((zc as i32 - 440).abs() <= 8, "zero crossings {zc}");
    }

    #[test]
    fn upsampling_preserves_frequency() {
        let x = sine(100.0, 1.0, 8_000);
        let y = resample_to_16k(&x, 8_000).unwrap();
        assert_eq!(y.len(), 16_000);
        let zc = zero_crossings(&y);
        assert!((zc as i32 - 100).abs() <= 4, "zero crossings {zc}");
    }

    #[test]
    fn amplitude_bounds_kept() {
        let x = sine(50.0, 0.25, 44_100);
        let y = resample_to_16k(&x, 44_100).unwrap();
        assert!(
            y.iter().all(|s| s.abs() <= 1.001),
            "max {}",
            y.iter().fold(0.0f32, |a, b| a.max(b.abs()))
        );
    }
}
