//! AvaFlow desktop/mobile shell — Tauri 2.
//!
//! Wires the core crates to the React front end and provides system-wide
//! dictation: global hotkeys (push-to-talk / toggle / Esc cancel), the
//! floating capsule window, clipboard paste injection, and the tray menu.

mod commands;
mod dictation;
mod state;
mod transcribe;

use state::AppState;
use tauri::Manager;
#[cfg(desktop)]
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, WebviewWindowBuilder, WindowEvent,
};

// Mobile builds (Android/iOS) load this library and call the generated
// JNI/C entry point; desktop uses main.rs.
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();
            let state = AppState::new(&handle)?;
            app.manage(state);

            #[cfg(desktop)]
            setup_desktop(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // close-to-tray: hide instead of exit (desktop only)
            #[cfg(desktop)]
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                if app.get_webview_window("main").is_some() {
                    window.hide().ok();
                    api.prevent_close();
                }
            }
            #[cfg(not(desktop))]
            let _ = (window, event);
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
            commands::show_capsule,
            commands::hide_capsule,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AvaFlow");
}

// Generate the mobile entry point (JNI symbol the Android runtime loads).
#[cfg(mobile)]
#[tauri::mobile_entry_point]
fn mobile_entry() {
    run()
}

/// Desktop-only: tray menu + global hotkeys.
#[cfg(desktop)]
fn setup_desktop(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // ── tray menu ──────────────────────────────────────────────────────
    let toggle = MenuItem::with_id(
        app,
        "toggle",
        "Toggle dictation (Ctrl+Space)",
        true,
        None::<&str>,
    )?;
    let show = MenuItem::with_id(app, "show", "Open AvaFlow", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &show, &quit])?;
    TrayIconBuilder::with_id("avaflow-tray")
        .icon(app.default_window_icon().cloned().ok_or("no icon")?)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("AvaFlow — offline dictation")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => {
                let _ = app.emit("hotkey-toggle-dictation", ());
            }
            "show" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    // ── global hotkeys ─────────────────────────────────────────────────
    // Ctrl+Space: toggle (start, or stop+paste). Esc: cancel silently.
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let gs = app.global_shortcut();
    gs.on_shortcut("Ctrl+Space", |app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            let _ = app.emit("hotkey-toggle-dictation", ());
        }
    })?;
    gs.on_shortcut("Escape", |app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            let _ = app.emit("hotkey-cancel-dictation", ());
        }
    })?;

    Ok(())
}

/// Create the small translucent floating capsule (always-on-top, draggable).
#[cfg(desktop)]
pub fn create_capsule(app: &tauri::AppHandle) -> Result<(), String> {
    if app.get_webview_window("capsule").is_some() {
        return Ok(());
    }
    WebviewWindowBuilder::new(app, "capsule", tauri::WebviewUrl::App("index.html".into()))
        .title("AvaFlow")
        .inner_size(360.0, 84.0)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}
