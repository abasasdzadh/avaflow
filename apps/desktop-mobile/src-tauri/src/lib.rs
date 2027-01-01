//! AvaFlow desktop/mobile shell — Tauri 2.
//!
//! Wires the core crates (asr-core, audio-io, tinyasr-adapter, model-manager,
//! post-process, storage) to the React front end via typed commands, and
//! provides system-wide dictation plumbing (mic capture thread + events).

mod commands;
mod state;
mod transcribe;

use state::AppState;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_global_shortcut::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();
            let state = AppState::new(&handle)?;
            app.manage(state);

            // Single-instance style guard for the dictation loop happens in
            // AppState; tray is added in commands::install_tray (Phase 4).
            log_setup();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::catalog_list,
            commands::catalog_refresh,
            commands::model_download,
            commands::model_delete,
            commands::model_verify,
            commands::model_import_local,
            commands::transcribe_file,
            commands::history_list,
            commands::history_add,
            commands::history_delete,
            commands::history_clear,
            commands::hotwords_list,
            commands::hotword_add,
            commands::hotword_delete,
            commands::hotword_toggle,
            commands::dictate_start,
            commands::dictate_stop,
            commands::dictate_cancel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AvaFlow");
}

fn log_setup() {
    // Minimal stderr logging; a proper tracing setup lands with Phase 4.
    std::env::set_var("RUST_LOG", "info");
}
