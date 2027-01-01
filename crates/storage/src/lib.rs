//! `storage` — 100% local persistence: SQLite + FTS5.
//!
//! * `history` — transcript records (with full-text search)
//! * `settings` — key/value preferences
//! * `hotwords` — custom vocabulary / context biasing entries
//!
//! Everything lives in one database file in the app data dir. Incognito
//! mode simply skips history writes — nothing leaves the device either way.

use rusqlite::Connection;
use std::path::Path;

pub mod history;
pub mod settings;

pub use history::{HistoryEntry, HistoryQuery};
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, StorageError>;

/// Open (or create) the database with schema migrations applied.
pub fn open(db_path: &Path) -> Result<Db> {
    if let Some(dir) = db_path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let conn = Connection::open(db_path)?;
    Db::migrate(conn)
}

/// In-memory database for tests and transient work.
pub fn open_in_memory() -> Result<Db> {
    Db::migrate(Connection::open_in_memory()?)
}

pub struct Db {
    conn: Connection,
}

/// Privacy modes: incognito sessions never touch `history`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum PrivacyMode {
    #[default]
    Private,
    Incognito,
}

impl Db {
    fn migrate(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS history (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                text        TEXT NOT NULL,
                language    TEXT,
                pack_id     TEXT,
                duration_s  REAL NOT NULL DEFAULT 0,
                created_at  INTEGER NOT NULL,      -- unix seconds
                source      TEXT NOT NULL DEFAULT 'dictation'  -- dictation|import
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS history_fts USING fts5(
                text, content='history', content_rowid='id',
                tokenize='unicode61'
            );

            -- keep FTS in sync with history
            CREATE TRIGGER IF NOT EXISTS history_ai AFTER INSERT ON history BEGIN
                INSERT INTO history_fts(rowid, text) VALUES (new.id, new.text);
            END;
            CREATE TRIGGER IF NOT EXISTS history_ad AFTER DELETE ON history BEGIN
                INSERT INTO history_fts(history_fts, rowid, text)
                    VALUES ('delete', old.id, old.text);
            END;
            CREATE TRIGGER IF NOT EXISTS history_au AFTER UPDATE ON history BEGIN
                INSERT INTO history_fts(history_fts, rowid, text)
                    VALUES ('delete', old.id, old.text);
                INSERT INTO history_fts(rowid, text) VALUES (new.id, new.text);
            END;

            CREATE TABLE IF NOT EXISTS settings (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS hotwords (
                id      INTEGER PRIMARY KEY AUTOINCREMENT,
                phrase  TEXT NOT NULL UNIQUE,
                weight  REAL NOT NULL DEFAULT 1.0,
                enabled INTEGER NOT NULL DEFAULT 1
            );
            "#,
        )?;
        Ok(Self { conn })
    }

    pub fn history(&self) -> history::History<'_> {
        history::History { conn: &self.conn }
    }

    pub fn settings(&self) -> settings::Settings<'_> {
        settings::Settings { conn: &self.conn }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_and_migrates_in_memory() {
        let db = open_in_memory().unwrap();
        let n: i64 = db
            .conn
            .query_row("SELECT count(*) FROM history", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn fts5_available() {
        let db = open_in_memory().unwrap();
        db.conn
            .execute(
                "INSERT INTO history_fts(history_fts) VALUES('integrity-check')",
                [],
            )
            .expect("FTS5 must be compiled into bundled sqlite");
    }

    #[test]
    fn persistent_db_roundtrip() {
        let dir = std::env::temp_dir().join(format!("avaflow-db-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("history.db");
        {
            let db = open(&path).unwrap();
            db.settings().set("theme", "dark").unwrap();
        }
        {
            let db = open(&path).unwrap();
            assert_eq!(db.settings().get("theme").unwrap().as_deref(), Some("dark"));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
