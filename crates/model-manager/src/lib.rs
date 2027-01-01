//! `model-manager` — everything about getting model packs onto disk, verified.
//!
//! * [`catalog`] — typed `models.json` schema, bundled fallback + remote refresh
//! * [`download`] — resumable HTTP Range downloads with SHA-256 verification,
//!   optional proxy / mirror base URL
//! * [`local_import`] — offline import of a user-supplied `.tzf` / `.gz` file
//! * [`registry`] — installed-pack registry in the app data dir

pub mod catalog;
pub mod download;
pub mod local_import;
pub mod registry;

pub use catalog::{Catalog, Pack, PackKind};
pub use download::{DownloadOptions, Downloader, Progress};
pub use registry::Registry;

#[derive(Debug, thiserror::Error)]
pub enum ModelManagerError {
    #[error("catalog error: {0}")]
    Catalog(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("hash mismatch for {file}: expected {expected}, got {actual}")]
    HashMismatch {
        file: String,
        expected: String,
        actual: String,
    },
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

impl From<reqwest::Error> for ModelManagerError {
    fn from(e: reqwest::Error) -> Self {
        ModelManagerError::Network(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, ModelManagerError>;
