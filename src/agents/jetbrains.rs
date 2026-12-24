use std::path::Path;
use std::time::UNIX_EPOCH;

use anyhow::Result;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use walkdir::WalkDir;

use super::mood;
use crate::archive::{Agent, Archive, Batch, Event, Kind};

const FOLDERS: [&str; 3] = ["Library/Application Support/JetBrains", ".config/JetBrains", "AppData/Roaming/JetBrains"];

/// JetBrains IDEs run other agents, so only sessions nobody else reported are added.
pub fn sync(home: &Path, archive: &mut Archive) -> Result<()> {
    let mut batch = Batch::default();
    for folder in FOLDERS.map(|folder| home.join(folder)) {
        for entry in WalkDir::new(folder).min_depth(3).max_depth(3).into_iter().flatten() {
            let path = entry.path();
            let named = |name: &str| path.extension().is_some_and(|extension| extension == name);
            if !named("agentsession") || !path.parent().is_some_and(|parent| parent.ends_with("aia-task-history")) {
                continue;
            }
            let content = std::fs::read_to_string(path).unwrap_or_default();
            let session = content.trim().rsplit(':').next().unwrap_or_default().to_string();
            let marker = format!("jetbrains:{session}:session");
            let known = archive.connection().query_row("SELECT 1 FROM event WHERE key = ?1", [&marker], |_| Ok(())).is_ok();
            if session.is_empty() || (!known && archive.knows_session(&session)) {
                continue;
            }
            let modified = entry.metadata().ok().and_then(|metadata| metadata.modified().ok());
            let at = modified.and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |age| age.as_secs() as i64);
            batch.events.push(Event::new(marker, Agent::JetBrains, Kind::Session, at, &session, "JetBrains"));
            batch.events.extend(prompts(&path.with_extension("events"), &session, at));
        }
    }
    archive.save(&batch)
}

// The log is a header and base64 JSON lines without timestamps, so prompts share the session's time.
fn prompts(path: &Path, session: &str, at: i64) -> Vec<Event> {
    let Ok(log) = std::fs::read_to_string(path) else { return Vec::new() };
    let decoded = log
        .lines()
        .skip(1)
        .map(|line| STANDARD.decode(line).ok().and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok()));
    let mut events = Vec::new();
    for (index, event) in decoded.enumerate() {
        let Some(event) = event.filter(|event| event["type"].as_str().is_some_and(|name| name.ends_with("UserPromptEvent"))) else {
            continue;
        };
        let prompt = Event::new(format!("jetbrains:{session}:{index}"), Agent::JetBrains, Kind::Prompt, at, session, "JetBrains");
        events.extend(mood::read(&prompt, event["prompt"].as_str().unwrap_or_default()));
        events.push(prompt);
    }
    events
}
