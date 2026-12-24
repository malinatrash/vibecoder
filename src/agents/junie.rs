use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;
use serde_json::Value;

use super::{language, mood};
use crate::archive::{Agent, Archive, Batch, Event, Kind};

pub fn sync(home: &Path, archive: &mut Archive) -> Result<()> {
    let Ok(sessions) = std::fs::read_dir(home.join(".junie/sessions")) else { return Ok(()) };
    for folder in sessions.flatten() {
        let session = folder.file_name().to_string_lossy().into_owned();
        let Ok(text) = std::fs::read_to_string(folder.path().join("events.jsonl")) else { continue };
        let source = format!("junie:{session}");
        if archive.cursor(&source) == text.len() as i64 {
            continue;
        }
        let mut batch = read(&text, &session);
        batch.cursor = Some((source, text.len() as i64));
        archive.save(&batch)?;
    }
    Ok(())
}

fn read(text: &str, session: &str) -> Batch {
    let mut batch = Batch::default();
    for (index, line) in text.lines().enumerate() {
        let Ok(line) = serde_json::from_str::<Value>(line) else { continue };
        let at = line["timestampMs"].as_i64().unwrap_or_default() / 1000;
        let event = |key: String, kind: Kind| Event::new(format!("junie:{session}:{key}"), Agent::Junie, kind, at, session, "Junie");
        if line["kind"] == "UserPromptEvent" {
            let text = line["prompt"].as_str().unwrap_or_default();
            let prompt = event(index.to_string(), Kind::Prompt);
            batch.events.extend(mood::read(&prompt, text));
            batch.events.push(prompt);
        }
        let update = &line["event"]["agentEvent"];
        let step = update["stepId"].as_str().unwrap_or_default();
        match update["kind"].as_str().unwrap_or_default() {
            "LlmResponseMetadataEvent" => {
                for (part, usage) in update["modelUsage"].as_array().into_iter().flatten().enumerate() {
                    let count = |field: &str| usage[field].as_i64().unwrap_or_default();
                    let output = count("outputTokens");
                    let tokens = output + count("inputTokens") + count("cacheInputTokens") + count("cacheCreateTokens");
                    let model = usage["model"].as_str().unwrap_or_default().rsplit('/').next().unwrap_or_default();
                    batch.events.push(event(format!("{index}:{part}"), Kind::Reply).named(model).usage(tokens, output));
                }
            }
            "FileChangesBlockUpdatedEvent" if update["status"] == "COMPLETED" => {
                for (part, change) in update["changes"].as_array().into_iter().flatten().enumerate() {
                    let path = ["afterRelativePath", "beforeRelativePath", "relativePath"].iter().find_map(|field| change[field].as_str());
                    let Some(language) = language::of(path.unwrap_or_default()) else { continue };
                    let side = |name: &str| change[name]["text"].as_str().unwrap_or_default();
                    let (added, removed) = count(side("beforeContent"), side("afterContent"));
                    batch.events.push(event(format!("{step}:{part}"), Kind::Edit).named(language).lines(added, removed));
                }
            }
            "TerminalBlockUpdatedEvent" | "ToolBlockUpdatedEvent" | "McpBlockUpdatedEvent" if update["status"] == "COMPLETED" => {
                batch.events.push(event(format!("{step}:tool"), Kind::Tool).named("Shell"));
            }
            "AgentTaskNameUpdatedEvent" => {
                if let Some(title) = ["name", "taskName", "title"].iter().find_map(|field| update[field].as_str()) {
                    batch.titles.push((session.to_string(), title.to_string()));
                }
            }
            _ => {}
        }
    }
    batch
}

// Junie stores both versions of a file, so lines are matched regardless of their order.
fn count(before: &str, after: &str) -> (i64, i64) {
    let mut balance: HashMap<&str, i64> = HashMap::new();
    after.lines().for_each(|line| *balance.entry(line).or_default() += 1);
    before.lines().for_each(|line| *balance.entry(line).or_default() -= 1);
    (balance.values().filter(|count| **count > 0).sum(), -balance.values().filter(|count| **count < 0).sum::<i64>())
}

#[cfg(test)]
mod tests {
    use super::count;

    #[test]
    fn only_changed_lines_count() {
        assert_eq!(count("a\nb\nc", "a\nx\ny\nc"), (2, 1));
        assert_eq!(count("", "a\nb"), (2, 0));
    }
}
