//! `tinyasr-ffi` — the C-ABI surface AvaFlow's Dart code binds to via
//! `dart:ffi` (Desktop / Android / iOS).
//!
//! Phase 1: skeleton with the engine handle + decode entry points.
//! Phase 2 fills in the full streaming/file API (tinyasr ≥ ded454f,
//! Symphonia decode, Rubato resample to 16 kHz mono f32).

/// Opaque engine handle (tinyasr Models + optional paragrapher + tinylid).
/// Phase 2 wires the real load/session API.
#[allow(dead_code)]
pub struct Engine {
    inner: tinyasr::Models,
}

/// C-ABI: create an engine from (decompressed) pack + VAD bytes.
/// Returns an opaque pointer; null on failure (see `avaflow_last_error`).
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_engine_new(
    _asr: *const u8,
    _asr_len: usize,
    _vad: *const u8,
    _vad_len: usize,
) -> *mut Engine {
    // Phase 2 wires the real tinyasr::Models::load.
    std::ptr::null_mut()
}

/// C-ABI: free an engine handle.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_engine_free(_engine: *mut Engine) {
    // Phase 2: drop the Box.
}

/// C-ABI: number of languages the loaded pack supports.
#[unsafe(no_mangle)]
pub extern "C" fn avaflow_engine_lang_count(_engine: *const Engine) -> u32 {
    0
}
