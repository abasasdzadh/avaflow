//! Transcription pipeline helpers shared by dictation and file jobs.

use std::path::Path;
use std::sync::Arc;

use audio_io::Pcm16k;
use post_process::{cleanup_transcript, NormalizeOptions, SpokenPunctuation};
use storage::PrivacyMode;

use crate::state::{AppState, EngineHandle};

/// Gzip helper: model files arrive as `.tzf.gz` etc.; tinyasr wants the raw payload.
pub fn gunzip_bytes(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut decoder = flate2::read::GzDecoder::new(raw);
    std::io::copy(&mut decoder, &mut out).map_err(|e| format!("gunzip: {e}"))?;
    Ok(out)
}

fn decompress_maybe(raw: Vec<u8>, file: &str) -> Result<Vec<u8>, String> {
    if file.ends_with(".gz") {
        gunzip_bytes(&raw)
    } else {
        Ok(raw)
    }
}

/// Load (or reuse) the engine for `pack_id`, including VAD, LID, paragrapher.
pub fn ensure_engine(
    state: &AppState,
    pack_id: &str,
) -> Result<Arc<tinyasr_adapter::TinyAsrEngine>, String> {
    {
        let guard = state.engine.lock().map_err(|e| e.to_string())?;
        if let Some(h) = guard.as_ref() {
            if h.pack_id == pack_id {
                return Ok(h.engine.clone());
            }
        }
    }

    let registry = state.registry()?;
    let catalog = state.catalog()?;

    let pack = catalog
        .pack(pack_id)
        .ok_or_else(|| format!("unknown pack {pack_id}"))?
        .clone();
    let pack_path = registry
        .path_of(&state.models_dir, pack_id)
        .ok_or_else(|| format!("pack {pack_id} is not installed"))?;
    let asr_bytes = decompress_maybe(
        std::fs::read(&pack_path).map_err(|e| e.to_string())?,
        &pack.file,
    )?;

    let vad = catalog
        .pack("silero_vad")
        .ok_or("silero_vad companion missing")?
        .clone();
    let vad_path = registry
        .path_of(&state.models_dir, "silero_vad")
        .ok_or("silero_vad is not installed")?;
    let vad_bytes = decompress_maybe(
        std::fs::read(&vad_path).map_err(|e| e.to_string())?,
        &vad.file,
    )?;

    let mut engine = tinyasr_adapter::TinyAsrEngine::from_bytes(pack_id, &asr_bytes, &vad_bytes)
        .map_err(|e| e.to_string())?;

    // optional paragrapher (tinypar)
    if let (Some(para_pack), Some(para_path)) = (
        catalog.pack("tinypar"),
        registry.path_of(&state.models_dir, "tinypar"),
    ) {
        if let Ok(para_raw) = std::fs::read(&para_path) {
            if let Ok(para_bytes) = decompress_maybe(para_raw, &para_pack.file) {
                let _ = engine.set_paragrapher(&para_bytes);
            }
        }
    }

    // optional tinylid (auto-detect preset)
    if let (Some(lid_pack), Some(lid_path)) = (
        catalog.pack("tinylid"),
        registry.path_of(&state.models_dir, "tinylid"),
    ) {
        if let Ok(lid_raw) = std::fs::read(&lid_path) {
            if let Ok(lid_bytes) = decompress_maybe(lid_raw, &lid_pack.file) {
                if let Ok(e) = engine.with_lid(&lid_bytes) {
                    engine = e;
                }
            }
        }
    }

    let arc = Arc::new(engine);
    let handle = EngineHandle {
        pack_id: pack_id.to_owned(),
        engine: arc.clone(),
    };
    *state.engine.lock().map_err(|e| e.to_string())? = Some(handle);
    Ok(arc)
}

/// Apply the user's cleanup settings to a transcript.
pub fn cleanup(
    t: asr_core::Transcript,
    opts: &NormalizeOptions,
    spoken: SpokenPunctuation,
) -> asr_core::Transcript {
    cleanup_transcript(&t, opts, Some(spoken))
}

/// Decode any media file to 16 kHz mono via audio-io.
pub fn decode_file(path: &Path) -> Result<Pcm16k, String> {
    audio_io::decode_to_16k_mono(path)
        .map(|d| d.pcm)
        .map_err(|e| e.to_string())
}

/// History add with privacy handling.
pub fn save_history(
    state: &AppState,
    text: &str,
    language: Option<&str>,
    pack_id: Option<&str>,
    duration_s: f32,
    source: &str,
    incognito: bool,
) -> Result<Option<i64>, String> {
    let db = state.db()?;
    let privacy = if incognito {
        PrivacyMode::Incognito
    } else {
        PrivacyMode::Private
    };
    db.history()
        .add(text, language, pack_id, duration_s, source, privacy)
        .map_err(|e| e.to_string())
}
