//! Key/value settings + hotwords table.

use rusqlite::params;

use crate::Result;

/// A hotword / custom-vocabulary entry for context biasing.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Hotword {
    pub id: i64,
    pub phrase: String,
    pub weight: f32,
    pub enabled: bool,
}

pub struct Settings<'a> {
    pub(crate) conn: &'a crate::Connection,
}

impl Settings<'_> {
    pub fn set(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<Option<String>> {
        let mut s = self
            .conn
            .prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = s.query_map(params![key], |r| r.get::<_, String>(0))?;
        Ok(rows.next().transpose()?)
    }

    pub fn remove(&self, key: &str) -> Result<bool> {
        let n = self
            .conn
            .execute("DELETE FROM settings WHERE key = ?1", params![key])?;
        Ok(n > 0)
    }

    // ── hotwords (custom vocabulary / context biasing) ──────────────────

    pub fn add_hotword(&self, phrase: &str, weight: f32) -> Result<i64> {
        let phrase = phrase.trim();
        if phrase.is_empty() {
            return Err(crate::StorageError::Sqlite(
                rusqlite::Error::InvalidParameterName("empty hotword".into()),
            ));
        }
        self.conn.execute(
            "INSERT INTO hotwords (phrase, weight, enabled) VALUES (?1, ?2, 1)
             ON CONFLICT(phrase) DO UPDATE SET weight = excluded.weight, enabled = 1",
            params![phrase, weight],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_hotwords(&self) -> Result<Vec<Hotword>> {
        let mut s = self
            .conn
            .prepare("SELECT id, phrase, weight, enabled FROM hotwords ORDER BY phrase")?;
        let rows = s.query_map([], |r| {
            Ok(Hotword {
                id: r.get(0)?,
                phrase: r.get(1)?,
                weight: r.get(2)?,
                enabled: r.get::<_, i64>(3)? != 0,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    pub fn set_hotword_enabled(&self, id: i64, enabled: bool) -> Result<bool> {
        let n = self.conn.execute(
            "UPDATE hotwords SET enabled = ?2 WHERE id = ?1",
            params![id, enabled as i64],
        )?;
        Ok(n > 0)
    }

    pub fn delete_hotword(&self, id: i64) -> Result<bool> {
        let n = self
            .conn
            .execute("DELETE FROM hotwords WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    /// Only enabled hotwords, ready for the engine config.
    pub fn enabled_hotwords(&self) -> Result<Vec<String>> {
        let mut s = self
            .conn
            .prepare("SELECT phrase FROM hotwords WHERE enabled = 1 ORDER BY phrase")?;
        let rows = s.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }
}
