<div align="center">

<img src="assets/icon.png" width="96" alt="Vibecoder icon" />

# Vibecoder

**Everything your AI coding agents have done on this machine, on one board.**
Sessions, lines, tokens, commits, streaks and a contribution calendar for Claude Code, Codex, OpenCode, Junie, JetBrains AI, Air and Copilot CLI. Native, local, no account.

[![CI](https://github.com/malinatrash/vibecoder/actions/workflows/ci.yml/badge.svg)](https://github.com/malinatrash/vibecoder/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-38BDF8.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-macOS-lightgrey)
![Rust](https://img.shields.io/badge/rust-1.95%2B-orange)

<img src="docs/screenshots/board.png" alt="The board: activity calendar, totals, prompts over time, agents, achievements and recent sessions" width="100%" />

</div>

## Why

Every agent keeps its own diary in its own format, and some of them throw old pages away: Claude Code deletes transcripts after 30 days by default. Vibecoder reads all the diaries, keeps the numbers in its own archive, and shows them together. A year from now you will still know what happened today.

## What is on the board

- **Activity calendar.** 53 weeks of cells, shaded by prompts, lines, tokens or things shipped. Click a day and the whole board shows only that day.
- **Totals.** Lines written, prompts, tokens, and what was shipped: commits, pushes and pull requests made by agents.
- **Rhythm.** Agent hours, the longest run, the most sessions working at once, current and best streak, time of day.
- **Shares.** Agents, languages, projects and models.
- **Achievements.** Sixteen of them, from Paper Mill to Night Shift. The nearest goals come first.
- **In perspective.** Your code as a stack of paper, as hours of typing, and as copies of War and Peace.
- **Manners.** How often you said thanks, how often you swore, and how often you cut an agent off.

Filter everything by period and by agent. Light and dark themes.

<img src="docs/screenshots/light.png" alt="The same board in the light theme" width="100%" />

## Build your own board

Press **Customize**, then drag widgets around, resize them by the corner, remove them or bring them back from the **Widgets** menu. The layout is saved.

<img src="docs/screenshots/customize.png" alt="Customize mode: every widget can be moved, resized and removed" width="100%" />

## Install

There are no signed builds yet, so build the app yourself. You need macOS, Xcode command line tools and Rust 1.95 or newer.

```bash
git clone https://github.com/malinatrash/vibecoder.git
```

```bash
cd vibecoder && packaging/macos.sh
```

The app appears in `target/release/bundle/Vibecoder.app`. Move it to Applications and open it.

Want to look around first? This opens the board with made-up data and touches nothing of yours:

```bash
cargo run --release -- --demo
```

And this prints a short summary to the terminal, without a window:

```bash
cargo run --release -- --stats
```

## Where the numbers come from

| Agent | Source |
|---|---|
| Claude Code | `~/.claude/projects` |
| Codex | `~/.codex/state_*.sqlite`, `~/.codex/thread_history_*.sqlite` |
| OpenCode | `~/.local/share/opencode/opencode.db` |
| Junie | `~/.junie/sessions` |
| JetBrains AI and Air | `aia-task-history` in the JetBrains settings folder |
| Copilot CLI | `~/.copilot/session-store.db` |

Vibecoder reads new entries when it starts and then once a minute. It never writes to these files.

A few things worth knowing:

- **Lines** are the added lines of the edits an agent made, including files it wrote through the shell. Generated and vendored files are left out: lock files, `node_modules`, protobuf output and the like. Rewriting a line twice counts twice.
- **Tokens** include cached input, which is why they look so large.
- **Codex** reports one token total per thread, so it lands on the thread's last day.
- **JetBrains AI** leaves little behind, mostly the fact that a session took place.
- **Agent hours** add up the time sessions were busy. A pause longer than five minutes ends a run.
- **OpenCode** support is tested on a synthetic database only. If your numbers look off, please open an issue.

## Privacy

Nothing leaves your machine: there is no server, no telemetry, and the app makes no network requests. The archive holds counts, dates, session titles, and the names of projects, languages, models and tools. It does not hold your prompts, replies or code. Some agents name a session after its first prompt, so a title can repeat a line of it.

The archive and the layout live in `~/Library/Application Support/Vibecoder`. Delete the folder to start over; days whose original logs are already gone will not come back.

## Development

```bash
cargo test
```

```bash
cargo clippy --all-targets -- --deny warnings
```

```text
src/agents/     one adapter per agent, plus languages, projects, shell commands and mood
src/archive/    the local archive: events, titles, reading positions
src/stats/      totals, shares, rhythm, achievements
src/board/      the grid: widgets, their sizes, the standard layout
src/widgets/    what each widget draws
src/app/        the window: toolbar, cards, background sync
src/demo.rs     made-up data for --demo
```

To add an agent, write an adapter that turns its logs into events and list it in `src/agents/mod.rs`. To add a widget, describe it in `src/board/widget.rs` and draw it in `src/widgets`.

Screenshots in this file are rendered from the demo data:

```bash
cargo run --features screenshot -- --demo --screenshot board.png --size 1280x1360
```

## License

[MIT](LICENSE)
