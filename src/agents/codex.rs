use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use rusqlite::Connection;
use serde::Deserialize;

use super::project::Projects;
use super::{language, mood, shell};
use crate::archive::{Agent, Archive, Batch, Event, Kind, open_foreign};

const ITEMS: &str = "
SELECT thread_id, turn_id, item_id, created_at_ms, item_type,
    CASE item_type
        WHEN 'userMessage' THEN item_json
        WHEN 'fileChange' THEN item_json
        WHEN 'commandExecution' THEN json_object(
            'command', json_extract(item_json, '$.command'),
            'exitCode', json_extract(item_json, '$.exitCode'))
        ELSE '{}'
    END
FROM thread_items WHERE created_at_ms > ?1";

struct Thread {
    agent: Agent,
    project: String,
    by_agent: bool,
}

/// Codex can import Claude sessions, stamping all of them with the import time.
#[derive(Deserialize)]
struct Import {
    source_path: PathBuf,
    imported_thread_id: String,
    imported_at: i64,
    source_modified_at: i64,
}

#[derive(Deserialize)]
struct Imports {
    records: Vec<Import>,
}

#[derive(Deserialize)]
struct UserMessage {
    content: Vec<Content>,
}

#[derive(Deserialize)]
struct Content {
    text: Option<String>,
}

#[derive(Deserialize)]
struct FileChange {
    changes: Vec<Change>,
}

#[derive(Deserialize)]
struct Change {
    path: String,
    kind: ChangeKind,
    diff: Option<String>,
}

#[derive(Deserialize)]
struct ChangeKind {
    #[serde(rename = "type")]
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Command {
    command: Option<String>,
    exit_code: Option<i64>,
}

pub fn sync(home: &Path, archive: &mut Archive) -> Result<()> {
    let folder = home.join(".codex");
    let Some(state) = latest(&folder, "state_") else { return Ok(()) };
    let imports = imports(&folder);
    let (threads, batch) = threads(&open_foreign(&state)?, &Projects::new(home), &imports)?;
    archive.save(&batch)?;
    if let Some(history) = latest(&folder, "thread_history_") {
        let source = "codex:thread_history";
        let mut batch = items(&open_foreign(&history)?, &threads, source, archive.cursor(source))?;
        batch.events = batch.events.into_iter().filter_map(|event| give_back(event, &imports, archive)).collect();
        archive.save(&batch)?;
    }
    Ok(())
}

fn imports(folder: &Path) -> HashMap<String, Import> {
    let file = std::fs::read(folder.join("external_agent_session_imports.json")).unwrap_or_default();
    let records = serde_json::from_slice::<Imports>(&file).map(|imports| imports.records).unwrap_or_default();
    records.into_iter().map(|import| (import.imported_thread_id.clone(), import)).collect()
}

// An imported event returns to Claude and to its own day, unless Claude still has the original.
fn give_back(event: Event, imports: &HashMap<String, Import>, archive: &Archive) -> Option<Event> {
    let Some(import) = imports.get(&event.session).filter(|import| event.at <= import.imported_at + 60) else { return Some(event) };
    let session = import.source_path.file_stem()?.to_string_lossy().into_owned();
    let at = import.source_modified_at / 1_000_000_000;
    (!archive.knows_session(&session)).then_some(Event { agent: Agent::Claude, session, at, ..event })
}

// Codex numbers its databases by schema version: state_5.sqlite, state_6.sqlite and so on.
fn latest(folder: &Path, prefix: &str) -> Option<PathBuf> {
    let version = |path: &PathBuf| path.file_name()?.to_str()?.strip_prefix(prefix)?.strip_suffix(".sqlite")?.parse::<u32>().ok();
    std::fs::read_dir(folder).ok()?.flatten().map(|entry| entry.path()).filter(|path| version(path).is_some()).max_by_key(version)
}

// Codex keeps one running token total per thread, so it lands on the day the thread was last used.
fn threads(db: &Connection, projects: &Projects, imports: &HashMap<String, Import>) -> Result<(HashMap<String, Thread>, Batch)> {
    let mut threads = HashMap::new();
    let mut batch = Batch::default();
    let mut query = db.prepare(
        "SELECT id, cwd, title, coalesce(model, ''), tokens_used, created_at, updated_at, source, coalesce(originator, '') FROM threads",
    )?;
    let mut rows = query.query([])?;
    while let Some(row) = rows.next()? {
        let (id, cwd, title, model): (String, String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?);
        let (tokens, created, updated): (i64, i64, i64) = (row.get(4)?, row.get(5)?, row.get(6)?);
        let (source, originator): (String, String) = (row.get(7)?, row.get(8)?);
        let agent = match originator.as_str() {
            name if name.starts_with("air") => Agent::Air,
            name if name.starts_with("JetBrains") => Agent::JetBrains,
            _ => Agent::Codex,
        };
        let project = projects.name(&cwd);
        let by_agent = source.contains("subagent");
        if !by_agent && !imports.contains_key(&id) {
            batch.events.push(Event::new(format!("codex:{id}:session"), agent, Kind::Session, created, &id, &project));
            batch.titles.push((id.clone(), title.lines().next().unwrap_or_default().chars().take(120).collect()));
        }
        if tokens > 0 {
            batch
                .events
                .push(Event::new(format!("codex:{id}:usage"), agent, Kind::Reply, updated, &id, &project).named(model).usage(tokens, 0));
        }
        threads.insert(id, Thread { agent, project, by_agent });
    }
    Ok((threads, batch))
}

fn items(db: &Connection, threads: &HashMap<String, Thread>, source: &str, since: i64) -> Result<Batch> {
    let mut batch = Batch::default();
    let mut last = since;
    let mut query = db.prepare(ITEMS)?;
    let mut rows = query.query([since])?;
    while let Some(row) = rows.next()? {
        let (thread, turn, item): (String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?);
        let (created, kind, json): (i64, String, String) = (row.get(3)?, row.get(4)?, row.get(5)?);
        last = last.max(created);
        let unknown = Thread { agent: Agent::Codex, project: "Unknown".into(), by_agent: false };
        let owner = threads.get(&thread).unwrap_or(&unknown);
        let key = format!("codex:{thread}:{turn}:{item}");
        let event = |kind: Kind| Event::new(key.as_str(), owner.agent, kind, created / 1000, &thread, &owner.project);
        match kind.as_str() {
            "userMessage" if !owner.by_agent => prompt(&json, event(Kind::Prompt), &mut batch.events),
            "fileChange" => edits(&json, event(Kind::Edit), &mut batch.events),
            "commandExecution" => command(&json, event(Kind::Tool), &mut batch.events),
            "mcpToolCall" | "webSearch" | "imageGeneration" | "dynamicToolCall" => batch.events.push(event(Kind::Tool).named(kind)),
            _ => {}
        }
    }
    batch.cursor = Some((source.to_string(), last));
    Ok(batch)
}

fn prompt(json: &str, prompt: Event, events: &mut Vec<Event>) {
    let Ok(message) = serde_json::from_str::<UserMessage>(json) else { return };
    let text = message.content.into_iter().filter_map(|content| content.text).collect::<Vec<_>>().join("\n");
    events.extend(mood::read(&prompt, &text));
    events.push(prompt);
}

fn edits(json: &str, edit: Event, events: &mut Vec<Event>) {
    let Ok(change) = serde_json::from_str::<FileChange>(json) else { return };
    for (index, change) in change.changes.into_iter().enumerate() {
        let Some(language) = language::of(&change.path) else { continue };
        let (added, removed) = count(&change.kind.name, change.diff.as_deref().unwrap_or_default());
        events.push(Event { key: format!("{}:{index}", edit.key), ..edit.clone() }.named(language).lines(added, removed));
    }
}

// New and deleted files carry their whole text, updates carry a unified diff.
fn count(kind: &str, diff: &str) -> (i64, i64) {
    let lines = diff.lines().count() as i64;
    let marked = |mark: char| diff.lines().filter(|line| line.starts_with(mark)).count() as i64;
    match kind {
        "add" => (lines, 0),
        "delete" => (0, lines),
        _ => (marked('+'), marked('-')),
    }
}

fn command(json: &str, tool: Event, events: &mut Vec<Event>) {
    let Ok(run) = serde_json::from_str::<Command>(json) else { return };
    let text = run.command.unwrap_or_default();
    if run.exit_code == Some(0) {
        for (index, name) in shell::ships(&text).into_iter().enumerate() {
            events.push(Event { key: format!("{}:{index}:{name}", tool.key), kind: Kind::Ship, ..tool.clone() }.named(name));
        }
    } else if run.exit_code.is_some() {
        events.push(Event { key: format!("{}:error", tool.key), kind: Kind::Error, ..tool.clone() });
    }
    events.push(tool.named("Shell"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_files_count_every_line_and_updates_only_marked_ones() {
        assert_eq!(count("add", "a\nb\n+c"), (3, 0));
        assert_eq!(count("update", "@@ -1 +1 @@\n-a\n+b\n+c\n d"), (2, 1));
        assert_eq!(count("delete", "a\nb"), (0, 2));
    }
}
