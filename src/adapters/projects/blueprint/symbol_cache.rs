//! Optional per-checkout cache of parse results. Linking and drift checks always run again.

use super::{symbols, sync};
use crate::application::navigation::Symbol;
use rusqlite::{Connection, OpenFlags, params};
use std::{path::Path, time::Duration};

// Changes to extraction or the stored representation invalidate all prior rows.
const FORMAT: &str = "rust-symbols-v1";

pub(super) struct SymbolCache(Connection);

impl SymbolCache {
    pub(super) fn open(root: &Path) -> Option<Self> {
        let directory = std::path::PathBuf::from(std::env::var_os("FLATCODE_CACHE_DIR")?);
        if !directory.is_absolute() {
            return None;
        }
        let directory = directory.canonicalize().ok()?;
        let root = root.canonicalize().ok()?;
        if directory.starts_with(&root) {
            return None;
        }
        let project = sync::digest(root.as_os_str().as_encoded_bytes());
        let path = directory.join(format!("{project}.sqlite3"));
        let db = Connection::open_with_flags(
            path,
            OpenFlags::default() | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .ok()?;
        db.busy_timeout(Duration::ZERO).ok()?;
        db.execute_batch(
            "PRAGMA trusted_schema=OFF;
             CREATE TABLE IF NOT EXISTS symbols(
                 path TEXT PRIMARY KEY, digest TEXT NOT NULL, format TEXT NOT NULL,
                 data BLOB NOT NULL, checksum TEXT NOT NULL
             );
             BEGIN",
        )
        .ok()?;
        Some(Self(db))
    }

    fn lookup(&self, path: &str, digest: &str, text: &str) -> Option<Vec<Symbol>> {
        let (data, checksum): (Vec<u8>, String) = self
            .0
            .query_row(
                "SELECT data, checksum FROM symbols WHERE path=?1 AND digest=?2 AND format=?3",
                params![path, digest, FORMAT],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .ok()?;
        if sync::digest(&data) != checksum {
            return None;
        }
        let symbols: Vec<Symbol> = serde_json::from_slice(&data).ok()?;
        symbols
            .iter()
            .all(|s| text.get(s.range.clone()).is_some())
            .then_some(symbols)
    }

    pub(super) fn parse(
        &self,
        path: &str,
        digest: &str,
        text: &str,
    ) -> Result<Vec<Symbol>, String> {
        if let Some(symbols) = self.lookup(path, digest, text) {
            return Ok(symbols);
        }
        let symbols = symbols::parse(path, text)?;
        // A busy or damaged cache must never prevent reading the current project.
        if let Ok(data) = serde_json::to_vec(&symbols) {
            let _ = self.0.execute(
                "INSERT OR REPLACE INTO symbols VALUES (?1, ?2, ?3, ?4, ?5)",
                params![path, digest, FORMAT, data, sync::digest(&data)],
            );
        }
        Ok(symbols)
    }

    pub(super) fn finish(self) {
        let _ = self.0.execute_batch("COMMIT");
    }
}
