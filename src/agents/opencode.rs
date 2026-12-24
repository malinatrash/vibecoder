use std::path::Path;

use anyhow::Result;

use super::project::Projects;
use crate::archive::{Agent, Archive, Batch, Event, Kind, open_foreign};

/// OpenCode already sums lines and tokens per session, so a session is one edit and one reply.
pub fn sync(home: &Path, archive: &mut Archive) -> Result<()> {
    let path = home.join(".local/share/opencode/opencode.db");
    if !path.exists() {
        return Ok(());
    }
    let db = open_foreign(&path)?;
    let projects = Projects::new(home);
    let mut batch = Batch::default();
    let mut query = db.prepare(
        "SELECT id, directory, title, coalesce(model, ''), time_updated / 1000, parent_id IS NOT NULL,
            coalesce(summary_additions, 0), coalesce(summary_deletions, 0), tokens_output + tokens_reasoning,
            tokens_input + tokens_output + tokens_reasoning + tokens_cache_read + tokens_cache_write
        FROM session",
    )?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let (id, folder, title, model): (String, String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?);
        let (at, child): (i64, bool) = (row.get(4)?, row.get(5)?);
        let project = projects.name(&folder);
        let event = |part: &str, kind: Kind| Event::new(format!("opencode:{id}:{part}"), Agent::OpenCode, kind, at, &id, &project);
        if !child {
            batch.events.push(event("session", Kind::Session));
            batch.titles.push((id.clone(), title));
        }
        let (added, removed, output, tokens): (i64, i64, i64, i64) = (row.get(6)?, row.get(7)?, row.get(8)?, row.get(9)?);
        if added + removed > 0 {
            batch.events.push(event("edit", Kind::Edit).named("Other").lines(added, removed));
        }
        if tokens > 0 {
            batch.events.push(event("usage", Kind::Reply).named(model_name(&model)).usage(tokens, output));
        }
    }
    let mut query = db.prepare(
        "SELECT message.id, session.id, session.directory, message.time_created / 1000
        FROM message JOIN session ON session.id = message.session_id
        WHERE json_extract(message.data, '$.role') = 'user' AND session.parent_id IS NULL",
    )?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let (id, session, folder): (String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?);
        let project = projects.name(&folder);
        batch.events.push(Event::new(format!("opencode:{id}"), Agent::OpenCode, Kind::Prompt, row.get(3)?, &session, &project));
    }
    archive.save(&batch)
}

// The column holds either a plain name or {"id": ..., "providerID": ...}.
fn model_name(model: &str) -> String {
    let parsed = serde_json::from_str::<serde_json::Value>(model).ok();
    parsed.as_ref().and_then(|value| value.get("id")).and_then(|id| id.as_str()).unwrap_or(model).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_and_prompts_are_read() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join(".local/share/opencode");
        std::fs::create_dir_all(&folder).unwrap();
        let db = rusqlite::Connection::open(folder.join("opencode.db")).unwrap();
        db.execute_batch(
            r#"CREATE TABLE session (id, directory, title, model, time_updated, parent_id, summary_additions, summary_deletions,
                tokens_input, tokens_output, tokens_reasoning, tokens_cache_read, tokens_cache_write);
            CREATE TABLE message (id, session_id, time_created, data);
            INSERT INTO session VALUES ('s', '/x/app', 'Fix', '{"id":"kimi"}', 1000000, NULL, 12, 3, 10, 20, 5, 100, 0);
            INSERT INTO message VALUES ('m', 's', 1000000, '{"role":"user"}'), ('n', 's', 1000000, '{"role":"assistant"}');"#,
        )
        .unwrap();
        let mut archive = Archive::in_memory().unwrap();
        sync(home.path(), &mut archive).unwrap();
        let row: (i64, i64, i64, String) = archive
            .connection()
            .query_row(
                "SELECT sum(kind = 'prompt'), sum(added), sum(tokens), max(CASE kind WHEN 'reply' THEN name END) FROM event",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .unwrap();
        assert_eq!(row, (1, 12, 135, "kimi".to_string()));
    }
}
