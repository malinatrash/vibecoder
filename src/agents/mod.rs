//! One adapter per agent. Each reads only what is new since the last sync.

mod claude;
mod codex;
mod copilot;
mod jetbrains;
mod junie;
mod language;
mod mood;
mod opencode;
mod project;
mod shell;

use std::path::Path;

use anyhow::Result;

use crate::archive::Archive;

type Adapter = (&'static str, fn(&Path, &mut Archive) -> Result<()>);

// JetBrains goes last: it only adds sessions the other agents do not know about.
const ADAPTERS: [Adapter; 6] = [
    ("Claude Code", claude::sync),
    ("Codex", codex::sync),
    ("OpenCode", opencode::sync),
    ("Junie", junie::sync),
    ("Copilot CLI", copilot::sync),
    ("JetBrains AI", jetbrains::sync),
];

/// Reads every agent; one broken log never stops the others.
pub fn sync(home: &Path, archive: &mut Archive) -> Vec<String> {
    ADAPTERS.iter().filter_map(|(name, sync)| sync(home, archive).err().map(|error| format!("{name}: {error:#}"))).collect()
}
