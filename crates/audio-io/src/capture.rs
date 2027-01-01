//! Microphone capture via `cpal` (feature `capture`).
//!
//! Opens the default (or user-selected) input device, converts to mono f32
//! at 16 kHz on the fly, and delivers fixed-size chunks to a callback.
//! Runs entirely on-device: no network, no telemetry.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use crate::resample::{resample_to_16k, TARGET_RATE};
use crate::AudioError;

/// Live mic stream handle. Dropping it stops capture.
pub struct MicStream {
    stream: cpal::Stream,
}

impl MicStream {
    pub fn start(
        device: Option<&str>,
        on_chunk: impl FnMut(&[f32]) + Send + 'static,
    ) -> Result<(Self, Receiver<Vec<f32>>), AudioError> {
        let host = cpal::default_host();
        let dev = match device {
            Some(name) => host
                .input_devices()
                .map_err(|e| AudioError::Capture(e.to_string()))?
                .find(|d| d.name().ok().as_deref() == Some(name))
                .ok_or_else(|| AudioError::Capture(format!("input device {name:?} not found")))?,
            None => host
                .default_input_device()
                .ok_or_else(|| AudioError::Capture("no input device".into()))?,
        };
        let supported = dev
            .supported_input_configs()
            .map_err(|e| AudioError::Capture(e.to_string()))?
            .find(|c| c.min_sample_rate().0 <= TARGET_RATE && TARGET_RATE <= c.max_sample_rate().0)
            .map(|c| c.with_sample_rate(cpal::SampleRate(TARGET_RATE)))
            .unwrap_or_else(|| dev.default_input_config().expect("no default input config"));
        let cfg: cpal::StreamConfig = supported.into();
        let channels = cfg.channels as usize;
        let src_rate = cfg.sample_rate.0;

        let (tx, rx): (Sender<Vec<f32>>, Receiver<Vec<f32>>) = std::sync::mpsc::channel();
        let sink = Arc::new(Mutex::new(on_chunk));
        let sink2 = sink.clone();
        let err_fn = move |e| eprintln!("avaflow capture error: {e}");
        let _ = &sink;

        // Accumulate + convert raw device audio → 16k mono in a worker.
        let (raw_tx, raw_rx) = std::sync::mpsc::channel::<Vec<f32>>();
        std::thread::spawn(move || {
            let mut acc: Vec<f32> = Vec::with_capacity(TARGET_RATE as usize);
            while let Ok(frame) = raw_rx.recv() {
                acc.extend_from_slice(&frame);
                if acc.len() >= 1024 {
                    let mono = resample_to_16k(&acc, src_rate).unwrap_or_default();
                    if !mono.is_empty() {
                        if let Ok(mut f) = sink2.lock() {
                            f(&mono);
                        }
                        let _ = tx.send(mono);
                    }
                    acc.clear();
                }
            }
        });

        let stream = dev
            .build_input_stream(
                &cfg,
                move |data: &[f32], _| {
                    // fold to mono
                    if channels <= 1 {
                        let _ = raw_tx.send(data.to_vec());
                    } else {
                        let n = data.len() / channels;
                        let mut mono = Vec::with_capacity(n);
                        for i in 0..n {
                            let mut sum = 0.0f32;
                            for c in 0..channels {
                                sum += data[i * channels + c];
                            }
                            mono.push(sum / channels as f32);
                        }
                        let _ = raw_tx.send(mono);
                    }
                },
                err_fn,
                None,
            )
            .map_err(|e| AudioError::Capture(e.to_string()))?;
        stream
            .play()
            .map_err(|e| AudioError::Capture(e.to_string()))?;

        Ok((
            Self {
                stream,
                _shared: sink,
            },
            rx,
        ))
    }
}

/// List available input devices for the Settings UI.
pub fn list_input_devices() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(devices) = cpal::default_host().input_devices() {
        for name in devices.flatten().filter_map(|d| d.name().ok()) {
            out.push(name);
        }
    }
    out
}
