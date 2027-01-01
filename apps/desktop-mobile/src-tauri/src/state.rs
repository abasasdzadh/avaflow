//! Shared app state: catalog cache, model paths, engine handle, DB.

use std::path::PathBuf;
use std::sync::Mutex;

use model_manager::{catalog::Catalog, Registry};
use storage::Db;

/// Everything long-lived lives here, managed by Tauri.
pub struct AppState {
    pub data_dir: PathBuf,
    pub models_dir: PathBuf,
    pub db_path: PathBuf,
    /// Parsed catalog (bundled fallback, refreshed on demand).
    pub catalog: Mutex<Option<Catalog>>,
    /// Loaded engine (None until a pack is activated).
    pub engine: Mutex<Option<EngineHandle>>,
    /// Live dictation session control (Phase 4 wires hotkeys/capsule).
    pub dictate: Mutex<Option<DictateControl>>,
}

/// A loaded engine + its pack id.
pub struct EngineHandle {
    pub pack_id: String,
    pub engine: std::sync::Arc<tinyasr_adapter::TinyAsrEngine>,
}

/// Placeholder control channel for the dictation thread (Phase 4).
pub struct DictateControl {
    pub stop: tokio::sync::mpsc::UnboundedSender<()>,
}

impl AppState {
    pub fn new(handle: &tauri::AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let data_dir = handle
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| std::env::temp_dir().join("avaflow"));
        std::fs::create_dir_all(&data_dir)?;
        let models_dir = data_dir.join("models");
        std::fs::create_dir_all(&models_dir)?;
        let db_path = data_dir.join("avaflow.db");

        Ok(Self {
            data_dir,
            models_dir,
            db_path,
            catalog: Mutex::new(None),
            engine: Mutex::new(None),
            dictate: Mutex::new(None),
        })
    }

    pub fn catalog(&self) -> Result<Catalog, String> {
        let mut guard = self.catalog.lock().map_err(|e| e.to_string())?;
        if guard.is_none() {
            let c = Catalog::bundled().map_err(|e| e.to_string())?;
            *guard = Some(c);
        }
        Ok(guard.as_ref().expect("just set").clone())
    }

    pub fn set_catalog(&self, c: Catalog) -> Result<(), String> {
        let mut guard = self.catalog.lock().map_err(|e| e.to_string())?;
        *guard = Some(c);
        Ok(())
    }

    pub fn db(&self) -> Result<storage::Db, String> {
        storage::open(&self.db_path).map_err(|e| e.to_string())
    }

    pub fn registry(&self) -> Result<Registry, String> {
        Registry::load(&self.models_dir).map_err(|e| e.to_string())
    }
}
