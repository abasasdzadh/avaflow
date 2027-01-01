//! System-wide dictation engine:
//!
//! * owns the tinyasr session on ONE dedicated thread (engine requirement)
//! * feeds it 16 kHz mono PCM from audio-io's cpal capture
//! * streams partials/finals to the UI (`dictate-event`)
//! * on finish: save clipboard → paste text into the focused app → restore
//!   (Windows Win32 / macOS CGEvent / Linux X11 via `enigo`; Wayland gets a
//!   graceful clipboard-only fallback)
//! * cancel: drop everything silently (privacy)

use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use asr_core::{AsrEngine, StreamEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;

pub enum Command {
    Stop,
    Cancel,
}

pub struct DictationHandle {
    pub tx: mpsc::Sender<Command>,
    pub thread: Option<std::thread::JoinHandle<()>>,
}

/// Start a dictation session on a dedicated thread.
#[allow(clippy::too_many_arguments)]
pub fn start(
    app: AppHandle,
    state: &AppState,
    engine: Arc<tinyasr_adapter::TinyAsrEngine>,
    language: Option<String>,
    beam: usize,
    hotwords: Vec<String>,
    paste_target: Option<String>,
    incognito: bool,
) -> Result<(), String> {
    // refuse double-start
    {
        let guard = state.dictate.lock().map_err(|e| e.to_string())?;
        if guard.is_some() {
            return Err("dictation already active".into());
        }
    }

    let app2 = app.clone();
    let (tx, rx) = mpsc::channel::<Command>();
    let models = engine.clone();

    let thread = std::thread::spawn(move || {
        let cfg = asr_core::EngineConfig {
            language,
            beam: beam.max(1),
            hotwords,
            ..Default::default()
        };
        let mut session = match models.open_session(&cfg) {
            Ok(s) => s,
            Err(e) => {
                let _ = app2.emit(
                    "dictate-event",
                    serde_json::json!({ "type": "error", "message": e.to_string() }),
                );
                return;
            }
        };

        // capture mic → session (same thread; the engine's worker pool
        // parallelizes inference internally via set_threads)
        let (chunk_tx, chunk_rx) = mpsc::channel::<Vec<f32>>();
        let capture = audio_io::capture::MicStream::start(None, move |chunk| {
            let _ = chunk_tx.send(chunk.to_vec());
        });

        let mut capture = match capture {
            Ok(c) => Some(c),
            Err(e) => {
                let _ = app2.emit(
                    "dictate-event",
                    serde_json::json!({ "type": "error", "message": e.to_string() }),
                );
                return;
            }
        };

        let mut cancelled = false;
        'outer: loop {
            // check for stop/cancel
            if let Ok(cmd) = rx.try_recv() {
                match cmd {
                    Command::Stop => break 'outer,
                    Command::Cancel => {
                        cancelled = true;
                        break 'outer;
                    }
                }
            }
            // drain audio chunks (non-blocking)
            let mut pushed = false;
            while let Ok(chunk) = chunk_rx.try_recv() {
                let rms = rms_of(&chunk);
                for ev in session.push(&chunk) {
                    emit_stream_event(&app2, &ev, rms);
                }
                pushed = true;
            }
            if !pushed {
                std::thread::sleep(Duration::from_millis(25));
            }
        }

        drop(capture.take());

        if cancelled {
            let _ = app2.emit("dictate-event", serde_json::json!({ "type": "cancelled" }));
            return;
        }

        // finalize
        for ev in session.finish() {
            emit_stream_event(&app2, &ev, 0.0);
        }
        let words = session.finalized_words();
        let mut text = String::new();
        for w in words {
            if !(w.join && !text.is_empty()) && !text.is_empty() {
                text.push(' ');
            }
            text.push_str(&w.text);
        }

        if text.trim().is_empty() {
            let _ = app2.emit("dictate-event", serde_json::json!({ "type": "empty" }));
            return;
        }

        let _ = app2.emit(
            "dictate-event",
            serde_json::json!({ "type": "final", "text": text }),
        );

        // paste into the focused app (if a paste target was requested)
        if paste_target.as_deref() == Some("clipboard-paste") {
            if let Err(e) = paste_text(&app2, &text) {
                log::warn!("paste failed: {e}; text left on clipboard");
                let _ = app2.emit(
                    "dictate-event",
                    serde_json::json!({ "type": "paste-fallback", "text": text }),
                );
            }
        }

        // local history (unless incognito)
        if !incognito {
            if let Ok(db) = app2.state::<AppState>().db() {
                let _ = db.history().add(
                    &text,
                    None,
                    None,
                    0.0,
                    "dictation",
                    storage::PrivacyMode::Private,
                );
            }
        }
    });

    // store the handle (drop the stale lock first)
    let mut guard = state.dictate.lock().map_err(|e| e.to_string())?;
    *guard = Some(DictationHandle {
        tx,
        thread: Some(thread),
    });
    Ok(())
}

/// Stop (finalize + paste) or cancel (silently drop).
pub fn signal(state: &AppState, cmd: Command) -> Result<(), String> {
    let mut guard = state.dictate.lock().map_err(|e| e.to_string())?;
    if let Some(handle) = guard.take() {
        let _ = handle.tx.send(cmd);
        if let Some(t) = handle.thread {
            let _ = t.join();
        }
    }
    Ok(())
}

fn rms_of(chunk: &[f32]) -> f32 {
    if chunk.is_empty() {
        return 0.0;
    }
    (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt()
}

fn emit_stream_event(app: &AppHandle, ev: &StreamEvent, level: f32) {
    let payload = match ev {
        StreamEvent::Partial { text } => {
            serde_json::json!({ "type": "partial", "text": text, "level": level })
        }
        StreamEvent::Finalized { words } => serde_json::json!({
            "type": "finalized",
            "words": words.iter().map(|w| serde_json::json!({
                "text": w.text, "start": w.start, "end": w.end, "join": w.join
            })).collect::<Vec<_>>(),
        }),
        StreamEvent::LanguageChanged { language } => {
            serde_json::json!({ "type": "language", "language": language })
        }
        StreamEvent::EndOfTurn => serde_json::json!({ "type": "endOfTurn" }),
        StreamEvent::Warning { message } => {
            serde_json::json!({ "type": "warning", "message": message })
        }
    };
    let _ = app.emit("dictate-event", payload);
}

// ── clipboard save → paste → restore ──────────────────────────────────

fn paste_text(app: &AppHandle, text: &str) -> Result<(), String> {
    // enigo abstracts Ctrl/Cmd+V across Windows/macOS/Linux(X11);
    // on Wayland (XDG_SESSION_TYPE=wayland) typing-based paste is unreliable,
    // so we only set the clipboard and let the UI announce the fallback.
    let wayland = std::env::var("XDG_SESSION_TYPE")
        .map(|v| v.eq_ignore_ascii_case("wayland"))
        .unwrap_or(false);
    if wayland {
        return Err("wayland detected — clipboard-only fallback".into());
    }

    use enigo::{Enigo, Keyboard as _, Settings};
    use tauri_plugin_clipboard_manager::ClipboardExt;

    // 1. save clipboard (restore afterwards — the user's data is sacred)
    let saved = app.clipboard().read_text().ok();
    // 2. clipboard ← dictated text
    app.clipboard()
        .write_text(text)
        .map_err(|e| e.to_string())?;
    std::thread::sleep(Duration::from_millis(120));
    // 3. paste into the focused app (enigo drives the key combo)
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    let paste = (enigo::Key::Meta, enigo::Key::Unicode('v'));
    #[cfg(not(target_os = "macos"))]
    let paste = (enigo::Key::Control, enigo::Key::Unicode('v'));
    enigo
        .key(paste.0, enigo::Direction::Press)
        .map_err(|e| e.to_string())?;
    enigo
        .key(paste.1, enigo::Direction::Click)
        .map_err(|e| e.to_string())?;
    enigo
        .key(paste.0, enigo::Direction::Release)
        .map_err(|e| e.to_string())?;
    // 4. restore the user's previous clipboard content
    std::thread::sleep(Duration::from_millis(250));
    if let Some(saved) = saved {
        let _ = app.clipboard().write_text(&saved);
    }
    Ok(())
}
