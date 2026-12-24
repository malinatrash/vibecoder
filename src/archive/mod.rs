//! The local archive: one SQLite file that outlives the agents' own logs.

mod event;

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use rusqlite::{Connection, OpenFlags, params};

pub use event::{Agent, Event, Kind};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS event (
    key TEXT PRIMARY KEY,
    agent TEXT NOT NULL,
    kind TEXT NOT NULL,
    at INTEGER NOT NULL,
    session TEXT NOT NULL,
    project TEXT NOT NULL,
    name TEXT NOT NULL,
    added INTEGER NOT NULL,
    removed INTEGER NOT NULL,
    tokens INTEGER NOT NULL,
    output INTEGER NOT NULL
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS event_kind_at ON event(kind, at);
CREATE TABLE IF NOT EXISTS session (id TEXT PRIMARY KEY, title TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS cursor (source TEXT PRIMARY KEY, position INTEGER NOT NULL) WITHOUT ROWID;
";

const INSERT: &str = "
INSERT INTO event VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
ON CONFLICT(key) DO UPDATE SET
    at = max(at, excluded.at),
    tokens = max(tokens, excluded.tokens),
    output = max(output, excluded.output)";

/// What one source yields: events, session titles and where to resume.
#[derive(Default)]
pub struct Batch {
    pub events: Vec<Event>,
    pub titles: Vec<(String, String)>,
    pub cursor: Option<(String, i64)>,
}

pub struct Archive {
    db: Connection,
}

impl Archive {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        Self::prepare(Connection::open(path).context("cannot open the archive")?)
    }

    #[cfg(test)]
    pub fn in_memory() -> Result<Self> {
        Self::prepare(Connection::open_in_memory()?)
    }

    fn prepare(db: Connection) -> Result<Self> {
        db.busy_timeout(std::time::Duration::from_secs(10))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.execute_batch(SCHEMA)?;
        Ok(Self { db })
    }

    pub fn connection(&self) -> &Connection {
        &self.db
    }

    pub fn cursor(&self, source: &str) -> i64 {
        self.db.query_row("SELECT position FROM cursor WHERE source = ?1", [source], |row| row.get(0)).unwrap_or_default()
    }

    pub fn knows_session(&self, id: &str) -> bool {
        self.db.query_row("SELECT 1 FROM event WHERE session = ?1 LIMIT 1", [id], |_| Ok(())).is_ok()
    }

    /// Events and the cursor land together, so a crash never skips a log.
    pub fn save(&mut self, batch: &Batch) -> Result<()> {
        let transaction = self.db.transaction()?;
        {
            let mut insert = transaction.prepare_cached(INSERT)?;
            for event in &batch.events {
                insert.execute(params![
                    event.key,
                    event.agent.code(),
                    event.kind.code(),
                    event.at,
                    event.session,
                    event.project,
                    event.name,
                    event.added,
                    event.removed,
                    event.tokens,
                    event.output,
                ])?;
            }
            let mut title = transaction.prepare_cached("INSERT OR REPLACE INTO session VALUES (?1, ?2)")?;
            for (id, text) in &batch.titles {
                title.execute([id, text])?;
            }
            if let Some((source, position)) = &batch.cursor {
                transaction.execute("INSERT OR REPLACE INTO cursor VALUES (?1, ?2)", params![source, position])?;
            }
        }
        transaction.commit()?;
        Ok(())
    }
}

pub fn folder() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("Vibecoder")
}

/// Opens another app's database without ever writing to it.
pub fn open_foreign(path: &Path) -> Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI;
    let readable = |db: &Connection| db.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(())).is_ok();
    if let Ok(db) = Connection::open_with_flags(path, flags)
        && readable(&db)
    {
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        return Ok(db);
    }
    // A WAL database whose owner is closed has no -shm file to share, so read it as a snapshot.
    Ok(Connection::open_with_flags(format!("{}?immutable=1", file_uri(&path.to_string_lossy())), flags)?)
}

fn file_uri(path: &str) -> String {
    let escaped = path.replace('%', "%25").replace('?', "%3f").replace('#', "%23");
    // C:\folder is written as file:///C:/folder.
    if escaped.as_bytes().get(1) == Some(&b':') { format!("file:///{}", escaped.replace('\\', "/")) } else { format!("file:{escaped}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_become_uris_on_every_system() {
        assert_eq!(file_uri("/Users/me/a#b.db"), "file:/Users/me/a%23b.db");
        assert_eq!(file_uri(r"C:\Users\me\a.db"), "file:///C:/Users/me/a.db");
    }

    #[test]
    fn the_same_event_is_stored_once_and_keeps_the_larger_usage() {
        let mut archive = Archive::in_memory().unwrap();
        let event = Event { tokens: 10, ..Event::new("a", Agent::Claude, Kind::Reply, 1, "s", "p") };
        let later = Event { tokens: 25, ..event.clone() };
        archive.save(&Batch { events: vec![event, later], ..Batch::default() }).unwrap();
        let row: (i64, i64) =
            archive.db.query_row("SELECT count(*), sum(tokens) FROM event", [], |row| Ok((row.get(0)?, row.get(1)?))).unwrap();
        assert_eq!(row, (1, 25));
    }
}
