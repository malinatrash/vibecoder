use std::borrow::Cow;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::Path;

use anyhow::Result;
use chrono::DateTime;
use serde::Deserialize;
use serde_json::value::RawValue;
use walkdir::WalkDir;

use super::project::Projects;
use super::{language, mood, shell};
use crate::archive::{Agent, Archive, Batch, Event, Kind};

#[derive(Deserialize)]
struct Line<'a> {
    #[serde(rename = "type", borrow)]
    kind: Cow<'a, str>,
    uuid: Option<String>,
    timestamp: Option<String>,
    #[serde(rename = "sessionId")]
    session: Option<String>,
    cwd: Option<String>,
    #[serde(rename = "isMeta")]
    meta: Option<bool>,
    #[serde(rename = "isSidechain")]
    sidechain: Option<bool>,
    #[serde(rename = "isCompactSummary")]
    summary: Option<bool>,
    #[serde(rename = "customTitle")]
    title: Option<String>,
    #[serde(borrow)]
    message: Option<&'a RawValue>,
    #[serde(rename = "toolUseResult", borrow)]
    result: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Message<'a> {
    id: Option<String>,
    model: Option<String>,
    usage: Option<Usage>,
    #[serde(borrow)]
    content: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Usage {
    input_tokens: Option<i64>,
    output_tokens: Option<i64>,
    cache_creation_input_tokens: Option<i64>,
    cache_read_input_tokens: Option<i64>,
}

#[derive(Deserialize)]
struct Block {
    #[serde(rename = "type")]
    kind: String,
    id: Option<String>,
    name: Option<String>,
    text: Option<String>,
    is_error: Option<bool>,
    tool_use_id: Option<String>,
    input: Option<Input>,
}

#[derive(Deserialize)]
struct Input {
    command: Option<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolResult<'a> {
    file_path: Option<String>,
    #[serde(borrow)]
    content: Option<&'a RawValue>,
    structured_patch: Option<Vec<Hunk>>,
    bash_edit_diff: Option<ShellDiff>,
    git_operation: Option<serde_json::Map<String, serde_json::Value>>,
}

#[derive(Deserialize)]
struct Hunk {
    lines: Vec<String>,
}

#[derive(Deserialize)]
struct ShellDiff {
    files: Option<Vec<ShellFile>>,
    unavailable: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShellFile {
    file_path: String,
    hunks: Vec<Hunk>,
}

#[derive(Default)]
struct Notes {
    batch: Batch,
    undiffed: HashSet<String>,
}

/// Transcripts are append-only, so every file is read from where it ended last time.
pub fn sync(home: &Path, archive: &mut Archive) -> Result<()> {
    let projects = Projects::new(home);
    let logs = WalkDir::new(home.join(".claude/projects")).into_iter().flatten();
    for log in logs.filter(|entry| entry.path().extension().is_some_and(|extension| extension == "jsonl")) {
        let source = log.path().to_string_lossy().into_owned();
        let size = log.metadata().map(|metadata| metadata.len() as i64).unwrap_or_default();
        let mut start = archive.cursor(&source);
        if size == start {
            continue;
        }
        if size < start {
            start = 0;
        }
        let batch = read(log.path(), &source, start, &projects)?;
        archive.save(&batch)?;
    }
    Ok(())
}

fn read(path: &Path, source: &str, start: i64, projects: &Projects) -> Result<Batch> {
    let mut reader = BufReader::with_capacity(1 << 20, File::open(path)?);
    reader.seek(SeekFrom::Start(start as u64))?;
    let mut notes = Notes::default();
    let mut position = start;
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        let length = reader.read_until(b'\n', &mut buffer)?;
        // A line without its newline is still being written.
        if length == 0 || buffer.last() != Some(&b'\n') {
            break;
        }
        position += length as i64;
        if let Ok(text) = std::str::from_utf8(&buffer) {
            parse(text, projects, &mut notes);
        }
    }
    settle(&mut notes);
    notes.batch.cursor = Some((source.to_string(), position));
    Ok(notes.batch)
}

fn parse(text: &str, projects: &Projects, notes: &mut Notes) {
    if !text.contains("\"uuid\"") && !text.contains("\"customTitle\"") {
        return;
    }
    let Ok(line) = serde_json::from_str::<Line>(text) else { return };
    let batch = &mut notes.batch;
    let Some(session) = line.session.clone() else { return };
    if let Some(title) = &line.title {
        batch.titles.push((session, title.clone()));
        return;
    }
    let (Some(uuid), Some(at)) = (line.uuid.as_deref(), line.timestamp.as_deref().and_then(seconds)) else { return };
    let project = projects.name(line.cwd.as_deref().unwrap_or_default());
    let event = |key: String, kind: Kind| Event::new(key, Agent::Claude, kind, at, &session, &project);
    match line.kind.as_ref() {
        "assistant" => reply(&line, uuid, event, &mut batch.events),
        "user" => {
            if let Some(result) = line.result
                && tool_result(result.get(), uuid, &event, &mut batch.events) == Diff::Missing
            {
                notes.undiffed.extend(answered(&line));
            }
            user(&line, uuid, event, &mut batch.events);
        }
        _ => {}
    }
}

fn reply(line: &Line, uuid: &str, event: impl Fn(String, Kind) -> Event, events: &mut Vec<Event>) {
    let Some(message) = line.message.and_then(|raw| serde_json::from_str::<Message>(raw.get()).ok()) else { return };
    if let Some(usage) = message.usage {
        let output = usage.output_tokens.unwrap_or_default();
        let tokens = output
            + usage.input_tokens.unwrap_or_default()
            + usage.cache_creation_input_tokens.unwrap_or_default()
            + usage.cache_read_input_tokens.unwrap_or_default();
        let model = message.model.unwrap_or_default();
        if tokens > 0 && !model.starts_with('<') {
            let id = message.id.unwrap_or_else(|| uuid.to_string());
            events.push(event(id, Kind::Reply).named(model).usage(tokens, output));
        }
    }
    for block in blocks(message.content) {
        if let ("tool_use", Some(id), Some(name)) = (block.kind.as_str(), block.id, block.name) {
            let command = block.input.and_then(|input| input.command);
            if let Some(script) = command.as_ref().and_then(|command| command.as_str()) {
                run(script, &id, &event, events);
            }
            events.push(event(id, Kind::Tool).named(name));
        }
    }
}

// Everything here is a guess until the result comes: see `settle`.
fn run(script: &str, id: &str, event: &impl Fn(String, Kind) -> Event, events: &mut Vec<Event>) {
    let commits = shell::ships(script).into_iter().filter(|name| *name == "commit").enumerate();
    events.extend(commits.map(|(index, name)| event(format!("{id}:{index}:commit"), Kind::Ship).named(name)));
    for (index, (path, lines)) in shell::writes(script).into_iter().enumerate() {
        if let Some(language) = language::of(&path) {
            events.push(event(format!("{id}:{index}:heredoc"), Kind::Edit).named(language).lines(lines, 0));
        }
    }
}

fn answered(line: &Line) -> Vec<String> {
    let message = line.message.and_then(|raw| serde_json::from_str::<Message>(raw.get()).ok());
    blocks(message.and_then(|message| message.content)).into_iter().filter_map(|block| block.tool_use_id).collect()
}

fn user(line: &Line, uuid: &str, event: impl Fn(String, Kind) -> Event, events: &mut Vec<Event>) {
    let Some(message) = line.message.and_then(|raw| serde_json::from_str::<Message>(raw.get()).ok()) else { return };
    let blocks = blocks(message.content);
    for block in blocks.iter().filter(|block| block.is_error == Some(true)) {
        let id = block.tool_use_id.as_deref().unwrap_or(uuid);
        events.push(event(format!("{id}:error"), Kind::Error));
    }
    let written: Vec<&str> =
        blocks.iter().filter_map(|block| block.text.as_deref()).map(str::trim).filter(|text| !text.is_empty()).collect();
    if written.iter().any(|text| text.starts_with("[Request interrupted")) {
        events.push(event(format!("{uuid}:interrupt"), Kind::Interrupt));
        return;
    }
    if line.meta == Some(true) || line.sidechain == Some(true) || line.summary == Some(true) || line.result.is_some() {
        return;
    }
    // Blocks that open with a tag or a system mark come from the harness, not from a person.
    let text = written.into_iter().filter(|text| !text.starts_with('<') && !text.starts_with("[SYSTEM")).collect::<Vec<_>>().join("\n");
    if !text.is_empty() {
        let prompt = event(uuid.to_string(), Kind::Prompt);
        events.extend(mood::read(&prompt, &text));
        events.push(prompt);
    }
}

#[derive(PartialEq)]
enum Diff {
    Known,
    Missing,
}

fn tool_result(raw: &str, uuid: &str, event: &impl Fn(String, Kind) -> Event, events: &mut Vec<Event>) -> Diff {
    let Ok(result) = serde_json::from_str::<ToolResult>(raw) else { return Diff::Known };
    if let (Some(path), Some(patch)) = (&result.file_path, &result.structured_patch) {
        let (mut added, removed) = count(patch);
        if patch.is_empty() {
            let content = result.content.and_then(|raw| serde_json::from_str::<String>(raw.get()).ok());
            added = content.map_or(0, |content| content.lines().count() as i64);
        }
        if let Some(language) = language::of(path) {
            events.push(event(format!("{uuid}:edit"), Kind::Edit).named(language).lines(added, removed));
        }
    }
    let diff = if result.bash_edit_diff.as_ref().is_some_and(|diff| diff.unavailable == Some(true)) { Diff::Missing } else { Diff::Known };
    let shell = result.bash_edit_diff.and_then(|diff| diff.files).unwrap_or_default();
    for (index, file) in shell.iter().enumerate() {
        if let Some(language) = language::of(&file.file_path) {
            let (added, removed) = count(&file.hunks);
            events.push(event(format!("{uuid}:shell:{index}"), Kind::Edit).named(language).lines(added, removed));
        }
    }
    for operation in result.git_operation.iter().flat_map(|operations| operations.iter()) {
        let created = operation.1.get("action").and_then(|action| action.as_str()).is_none_or(|action| action == "created");
        if matches!(operation.0.as_str(), "push" | "pr") && created {
            events.push(event(format!("{uuid}:{}", operation.0), Kind::Ship).named(operation.0.as_str()));
        }
    }
    diff
}

// A commit stays unless its command failed; a heredoc counts only where Claude Code had no diff to offer.
fn settle(notes: &mut Notes) {
    let events = &mut notes.batch.events;
    let failed: HashSet<String> = events.iter().filter_map(|event| event.key.strip_suffix(":error")).map(str::to_string).collect();
    events.retain(|event| {
        let mut parts = event.key.split(':');
        let id = parts.next().unwrap_or_default();
        match parts.next_back() {
            Some("commit") => !failed.contains(id),
            Some("heredoc") => !failed.contains(id) && notes.undiffed.contains(id),
            _ => true,
        }
    });
}

fn blocks(content: Option<&RawValue>) -> Vec<Block> {
    let Some(content) = content.map(RawValue::get) else { return Vec::new() };
    if content.starts_with('"') {
        let text = serde_json::from_str(content).ok();
        return vec![Block { kind: "text".into(), id: None, name: None, text, is_error: None, tool_use_id: None, input: None }];
    }
    serde_json::from_str(content).unwrap_or_default()
}

fn count(hunks: &[Hunk]) -> (i64, i64) {
    let marked = |mark: char| hunks.iter().flat_map(|hunk| &hunk.lines).filter(|line| line.starts_with(mark)).count() as i64;
    (marked('+'), marked('-'))
}

fn seconds(timestamp: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(timestamp).ok().map(|at| at.timestamp())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(lines: &[&str]) -> Vec<Event> {
        let mut notes = Notes::default();
        let projects = Projects::new(Path::new("/Users/me"));
        lines.iter().for_each(|line| parse(line, &projects, &mut notes));
        settle(&mut notes);
        notes.batch.events
    }

    #[test]
    fn harness_messages_are_not_prompts() {
        let line = |content: &str| {
            format!(
                r#"{{"type":"user","uuid":"{}","sessionId":"s","timestamp":"2026-12-01T10:00:00Z","cwd":"/Users/me/app","message":{{"content":{content}}}}}"#,
                content.len()
            )
        };
        let typed = line(r#""fix the bug""#);
        let injected = line(r#""<task-notification>done</task-notification>""#);
        let mixed = line(r#"[{"type":"text","text":"<system-reminder>x</system-reminder>"},{"type":"text","text":"ship it"}]"#);
        let kinds: Vec<Kind> = events(&[&typed, &injected, &mixed]).iter().map(|event| event.kind).collect();
        assert_eq!(kinds, [Kind::Prompt, Kind::Prompt]);
    }

    #[test]
    fn a_failed_commit_is_not_a_commit() {
        let run = |id: &str| {
            format!(
                r#"{{"type":"assistant","uuid":"{id}","sessionId":"s","timestamp":"2026-12-01T10:00:00Z","message":{{"content":[{{"type":"tool_use","id":"{id}","name":"Bash","input":{{"command":"git commit -m x"}}}}]}}}}"#
            )
        };
        let failure = r#"{"type":"user","uuid":"r","sessionId":"s","timestamp":"2026-12-01T10:00:01Z","message":{"content":[{"type":"tool_result","tool_use_id":"two","is_error":true}]}}"#;
        let shipped: Vec<String> = events(&[&run("one"), &run("two"), failure])
            .into_iter()
            .filter(|event| event.kind == Kind::Ship)
            .map(|event| event.key)
            .collect();
        assert_eq!(shipped, ["one:0:commit"]);
    }

    #[test]
    fn a_heredoc_counts_only_without_a_diff() {
        let run = |id: &str| {
            format!(
                r#"{{"type":"assistant","uuid":"{id}","sessionId":"s","timestamp":"2026-12-01T10:00:00Z","message":{{"content":[{{"type":"tool_use","id":"{id}","name":"Bash","input":{{"command":"cat > a.rs <<E\n1\n2\nE"}}}}]}}}}"#
            )
        };
        let done = |id: &str, unavailable: bool| {
            format!(
                r#"{{"type":"user","uuid":"r{id}","sessionId":"s","timestamp":"2026-12-01T10:00:01Z","message":{{"content":[{{"type":"tool_result","tool_use_id":"{id}"}}]}},"toolUseResult":{{"bashEditDiff":{{"files":[],"unavailable":{unavailable}}}}}}}"#
            )
        };
        let lines = [run("one"), done("one", true), run("two"), done("two", false)];
        let events = events(&lines.each_ref().map(String::as_str));
        let edits: Vec<_> = events.iter().filter(|event| event.kind == Kind::Edit).map(|event| (event.key.as_str(), event.added)).collect();
        assert_eq!(edits, [("one:0:heredoc", 2)]);
    }

    #[test]
    fn a_patch_counts_added_and_removed_lines() {
        let line = r#"{"type":"user","uuid":"u","sessionId":"s","timestamp":"2026-12-01T10:00:00Z","cwd":"/Users/me/app","message":{"content":[{"type":"tool_result","content":"ok"}]},"toolUseResult":{"filePath":"/Users/me/app/main.rs","structuredPatch":[{"lines":[" a","+b","+c","-d"]}]}}"#;
        let events = events(&[line]);
        assert_eq!((events[0].kind, events[0].name.as_str(), events[0].added, events[0].removed), (Kind::Edit, "Rust", 2, 1));
    }
}
