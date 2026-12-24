use std::path::Path;

use anyhow::Result;

use super::mood;
use super::project::Projects;
use crate::archive::{Agent, Archive, Batch, Event, Kind, open_foreign};

pub fn sync(home: &Path, archive: &mut Archive) -> Result<()> {
    let path = home.join(".copilot/session-store.db");
    if !path.exists() {
        return Ok(());
    }
    let db = open_foreign(&path)?;
    let projects = Projects::new(home);
    let mut batch = Batch::default();
    let mut query = db.prepare(
        "SELECT turns.id, session_id, coalesce(cwd, ''), coalesce(user_message, ''), unixepoch(timestamp), coalesce(summary, '')
        FROM turns JOIN sessions ON sessions.id = session_id",
    )?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let (id, session, folder, text): (i64, String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?);
        let project = projects.name(&folder);
        let at: Option<i64> = row.get(4)?;
        let prompt = Event::new(format!("copilot:turn:{id}"), Agent::Copilot, Kind::Prompt, at.unwrap_or_default(), &session, &project);
        batch.events.extend(mood::read(&prompt, &text));
        batch.events.push(prompt);
        batch.titles.push((session, row.get(5)?));
    }
    let mut query = db.prepare(
        "SELECT usage.id, session_id, coalesce(cwd, ''), model, unixepoch(usage.created_at), coalesce(output_tokens, 0),
            coalesce(input_tokens, 0) + coalesce(output_tokens, 0)
        FROM assistant_usage_events usage JOIN sessions ON sessions.id = session_id",
    )?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let (id, session, folder, model): (i64, String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?);
        let at: Option<i64> = row.get(4)?;
        let project = projects.name(&folder);
        let reply = Event::new(format!("copilot:usage:{id}"), Agent::Copilot, Kind::Reply, at.unwrap_or_default(), &session, &project);
        batch.events.push(reply.named(model).usage(row.get(6)?, row.get(5)?));
    }
    archive.save(&batch)
}
