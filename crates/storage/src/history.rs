//! Transcript history: insert, FTS5 search, list, delete, export payloads.

use rusqlite::{params, Connection, Row};

use crate::{PrivacyMode, Result};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: i64,
    pub text: String,
    pub language: Option<String>,
    pub pack_id: Option<String>,
    pub duration_s: f32,
    pub created_at: i64,
    pub source: String,
}

#[derive(Debug, Clone, Default)]
pub struct HistoryQuery {
    /// FTS5 query (prefix match per token).
    pub search: Option<String>,
    pub limit: u32,
    pub offset: u32,
}

pub struct History<'a> {
    pub(crate) conn: &'a Connection,
}

impl History<'_> {
    /// Append a transcript. Incognito callers simply don't call this.
    pub fn add(
        &self,
        text: &str,
        language: Option<&str>,
        pack_id: Option<&str>,
        duration_s: f32,
        source: &str,
        privacy: PrivacyMode,
    ) -> Result<Option<i64>> {
        if privacy == PrivacyMode::Incognito {
            return Ok(None); // privacy: nothing persisted, nothing logged
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        self.conn.execute(
            "INSERT INTO history (text, language, pack_id, duration_s, created_at, source)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![text, language, pack_id, duration_s, now, source],
        )?;
        Ok(Some(self.conn.last_insert_rowid()))
    }

    fn row_to_entry(r: &Row<'_>) -> rusqlite::Result<HistoryEntry> {
        Ok(HistoryEntry {
            id: r.get(0)?,
            text: r.get(1)?,
            language: r.get(2)?,
            pack_id: r.get(3)?,
            duration_s: r.get(4)?,
            created_at: r.get(5)?,
            source: r.get(6)?,
        })
    }

    /// List (optionally full-text searched) history, newest first.
    pub fn list(&self, q: &HistoryQuery) -> Result<Vec<HistoryEntry>> {
        let limit = if q.limit == 0 { 100 } else { q.limit.min(500) };
        let offset = q.offset;
        match &q.search {
            None => {
                let stmt = format!(
                    "SELECT id, text, language, pack_id, duration_s, created_at, source
                     FROM history ORDER BY created_at DESC, id DESC LIMIT {limit} OFFSET {offset}"
                );
                let mut s = self.conn.prepare(&stmt)?;
                let rows = s.query_map([], Self::row_to_entry)?;
                Ok(rows.collect::<std::result::Result<_, _>>()?)
            }
            Some(raw) => {
                let fts = to_fts_query(raw);
                let stmt = format!(
                    "SELECT h.id, h.text, h.language, h.pack_id, h.duration_s, h.created_at, h.source
                     FROM history_fts f JOIN history h ON h.id = f.rowid
                     WHERE history_fts MATCH ?1
                     ORDER BY rank DESC, h.created_at DESC
                     LIMIT {limit} OFFSET {offset}"
                );
                let mut s = self.conn.prepare(&stmt)?;
                let rows = s.query_map(params![fts], Self::row_to_entry)?;
                Ok(rows.collect::<std::result::Result<_, _>>()?)
            }
        }
    }

    pub fn count(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT count(*) FROM history", [], |r| r.get(0))?)
    }

    /// Convenience: FTS search with default paging.
    pub fn search_text(&self, query: &str) -> Vec<HistoryEntry> {
        self.list(&HistoryQuery {
            search: Some(query.to_owned()),
            limit: 100,
            offset: 0,
        })
        .unwrap_or_default()
    }

    pub fn get(&self, id: i64) -> Result<Option<HistoryEntry>> {
        let mut s = self.conn.prepare(
            "SELECT id, text, language, pack_id, duration_s, created_at, source
             FROM history WHERE id = ?1",
        )?;
        let mut rows = s.query_map(params![id], Self::row_to_entry)?;
        Ok(rows.next().transpose()?)
    }

    pub fn delete(&self, id: i64) -> Result<bool> {
        let n = self
            .conn
            .execute("DELETE FROM history WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    /// Remove everything (Settings → Clear history).
    pub fn clear(&self) -> Result<()> {
        self.conn.execute("DELETE FROM history", [])?;
        Ok(())
    }
}

/// User-typed query → FTS5 MATCH expression: every token becomes `tok*`
/// so "گفت‌وگو" prefix-matches; quotes preserved for exact phrases.
fn to_fts_query(raw: &str) -> String {
    raw.split_whitespace()
        .map(|t| {
            let escaped = t.replace('"', "\"\"");
            format!("\"{escaped}\"*")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_in_memory;

    fn db() -> crate::Db {
        open_in_memory().unwrap()
    }

    #[test]
    fn add_list_delete() {
        let db = db();
        let h = db.history();
        let id = h
            .add(
                "سلام دنیا این یک آزمایش است",
                Some("fa"),
                Some("fa"),
                3.2,
                "dictation",
                PrivacyMode::Private,
            )
            .unwrap()
            .unwrap();
        let id2 = h
            .add(
                "hello world from english",
                Some("en"),
                Some("en-fa"),
                2.0,
                "import",
                PrivacyMode::Private,
            )
            .unwrap()
            .unwrap();
        assert_ne!(id, id2);

        let all = h.list(&HistoryQuery::default()).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].text, "hello world from english"); // newest first

        assert!(h.delete(id).unwrap());
        assert_eq!(h.list(&HistoryQuery::default()).unwrap().len(), 1);
    }

    #[test]
    fn incognito_writes_nothing() {
        let db = db();
        let h = db.history();
        let r = h
            .add(
                "secret",
                None,
                None,
                1.0,
                "dictation",
                PrivacyMode::Incognito,
            )
            .unwrap();
        assert!(r.is_none());
        assert_eq!(h.count().unwrap(), 0);
    }

    #[test]
    fn fts_search_fa_and_en() {
        let db = db();
        let h = db.history();
        h.add(
            "گفت‌وگو با دوستان درباره پروژه",
            Some("fa"),
            None,
            4.0,
            "dictation",
            PrivacyMode::Private,
        )
        .unwrap();
        h.add(
            "meeting notes about the engine",
            Some("en"),
            None,
            2.0,
            "dictation",
            PrivacyMode::Private,
        )
        .unwrap();

        let fa = h.search_text("دوستان");
        assert_eq!(fa.len(), 1);
        assert!(fa[0].text.contains("گفت‌وگو"));

        let en = h.search_text("engine");
        assert_eq!(en.len(), 1);
        assert!(en[0].text.contains("engine"));

        // prefix search
        let pre = h.search_text("eng");
        assert_eq!(pre.len(), 1);
    }

    #[test]
    fn update_via_delete_reindex() {
        let db = db();
        let h = db.history();
        let id = h
            .add(
                "old text about cats",
                None,
                None,
                1.0,
                "dictation",
                PrivacyMode::Private,
            )
            .unwrap()
            .unwrap();
        assert_eq!(h.search_text("cats").len(), 1);
        self::rusqlite_stub_update(h.conn, id, "new text about dogs");
        assert_eq!(h.search_text("cats").len(), 0);
        assert_eq!(h.search_text("dogs").len(), 1);
    }

    // helper: real UPDATE to exercise the FTS reindex trigger
    fn rusqlite_stub_update(conn: &Connection, id: i64, new_text: &str) {
        conn.execute(
            "UPDATE history SET text = ?2 WHERE id = ?1",
            params![id, new_text],
        )
        .unwrap();
    }

    #[test]
    fn clear_removes_all() {
        let db = db();
        let h = db.history();
        h.add("a", None, None, 1.0, "dictation", PrivacyMode::Private)
            .unwrap();
        h.add("b", None, None, 1.0, "dictation", PrivacyMode::Private)
            .unwrap();
        h.clear().unwrap();
        assert_eq!(h.count().unwrap(), 0);
        assert_eq!(h.search_text("a").len(), 0);
    }

    #[test]
    fn pagination() {
        let db = db();
        let h = db.history();
        for i in 0..5 {
            h.add(
                &format!("entry {i}"),
                None,
                None,
                1.0,
                "dictation",
                PrivacyMode::Private,
            )
            .unwrap();
        }
        let page1 = h
            .list(&HistoryQuery {
                limit: 2,
                offset: 0,
                ..Default::default()
            })
            .unwrap();
        let page2 = h
            .list(&HistoryQuery {
                limit: 2,
                offset: 2,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(page1.len(), 2);
        assert_eq!(page2.len(), 2);
        assert_ne!(page1[0].id, page2[0].id);
    }
}
