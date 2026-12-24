<div align="center">

<img src="assets/icon.png" width="96" alt="Vibecoder icon" />

# Vibecoder

**Everything your AI coding agents have done on this machine, on one board.**
Sessions, lines, tokens, commits, streaks and a contribution calendar for Claude Code, Codex, OpenCode, Junie, JetBrains AI, Air and Copilot CLI. Native, local, no account.

[![CI](https://github.com/malinatrash/vibecoder/actions/workflows/ci.yml/badge.svg)](https://github.com/malinatrash/vibecoder/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-38BDF8.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/malinatrash/vibecoder?color=38BDF8)](https://github.com/malinatrash/vibecoder/releases/latest)
![Platforms](https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-lightgrey)

<img src="docs/screenshots/board.jpg" alt="The board in glass: activity calendar, totals, prompts over time, agents, achievements and recent sessions" width="100%" />

</div>

## Why

Every agent keeps its own diary in its own format, and some of them throw old pages away: Claude Code deletes transcripts after 30 days by default. Vibecoder reads all the diaries, keeps the numbers in its own archive, and shows them together. A year from now you will still know what happened today.

## What is on the board

- **Activity calendar.** A year of cells, up to two in a wide window, shaded by prompts, lines, tokens or things shipped. Click a day and the whole board shows only that day.
- **Totals.** Lines written, prompts, tokens, and what was shipped: commits, pushes and pull requests made by agents.
- **Rhythm.** Agent hours, the longest run, the most sessions working at once, current and best streak, time of day.
- **Shares.** Agents, languages, projects and models.
- **Achievements.** Sixteen of them, from Paper Mill to Night Shift. The nearest goals come first.
- **In perspective.** Your code as a stack of paper, as hours of typing, and as copies of War and Peace.
- **Manners.** How often you said thanks, how often you swore, and how often you cut an agent off.

Filter everything by period and by agent. Light and dark themes, both made of glass over a blue sky.

<img src="docs/screenshots/light.jpg" alt="The same board in the light theme" width="100%" />

## Build your own board

Press **Customize**, then drag cards around, resize them by the corner, remove them or bring them back from the **Widgets** menu. The layout is saved.

<img src="docs/screenshots/customize.jpg" alt="Customize mode: every widget can be moved, resized and removed" width="100%" />

## Install

Take the package for your system from the [latest release](https://github.com/malinatrash/vibecoder/releases/latest):

| System | Package |
|---|---|
| macOS 12 or newer, Apple silicon and Intel | `macos-universal.dmg` |
| Windows 10 or newer | `windows-x64-setup.exe` or `windows-arm64-setup.exe`; the `.zip` needs no installation |
| Debian, Ubuntu and relatives | `linux-x86_64.deb` or `linux-aarch64.deb` |
| Any other Linux | `.AppImage`, or `.tar.gz` with the bare program |

The packages are not signed with a paid certificate, so the system warns you the first time:

- **macOS:** try to open the app once, then allow it in System Settings, Privacy & Security, with **Open Anyway**.
- **Windows:** in the SmartScreen window press **More info**, then **Run anyway**.

You need a GPU with Metal, DirectX 12 or Vulkan. Any computer of the last ten years has one.

### Build it yourself

You need Rust 1.95 or newer. On Linux also `libxkbcommon-dev` and `libwayland-dev`.

```bash
git clone https://github.com/malinatrash/vibecoder.git
```

```bash
cd vibecoder && cargo run --release
```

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

The folders are the same on every system; on Windows `~` is your user folder. Vibecoder reads new entries when it starts and then once a minute. It never writes to these files.

A few things worth knowing:

- **Lines** are the added lines of the edits an agent made, including files it wrote through the shell. Generated and vendored files are left out: lock files, `node_modules`, protobuf output and the like. Rewriting a line twice counts twice.
- **Tokens** include cached input, which is why they look so large.
- **Codex** reports one token total per thread, so it lands on the thread's last day.
- **JetBrains AI** leaves little behind, mostly the fact that a session took place.
- **Agent hours** add up the time sessions were busy. A pause longer than five minutes ends a run.
- **OpenCode** support is tested on a synthetic database only, and on Windows and Linux so are all the others. If your numbers look off, please open an issue.

## Privacy

Nothing leaves your machine: there is no server, no telemetry, and the app makes no network requests. The archive holds counts, dates, session titles, and the names of projects, languages, models and tools. It does not hold your prompts, replies or code. Some agents name a session after its first prompt, so a title can repeat a line of it.

The archive and the layout live in the `Vibecoder` folder inside `~/Library/Application Support` on macOS, `%APPDATA%` on Windows and `~/.local/share` on Linux. Delete the folder to start over; days whose original logs are already gone will not come back.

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
src/board/      the grid: widgets, their sizes, how cards make room for each other
src/widgets/    what each widget draws
src/app/        the window: toolbar, cards, background sync
src/theme.rs    glass, colors, icons
src/demo.rs     made-up data for --demo
packaging/      one script per system
```

To add an agent, write an adapter that turns its logs into events and list it in `src/agents/mod.rs`. To add a widget, describe it in `src/board/widget.rs` and draw it in `src/widgets`.

Screenshots in this file are rendered from the demo data, without a window:

```bash
cargo run -- --demo --screenshot board.png --size 1280x1360
```

A tag like `v0.2.0` builds, tries out and publishes the packages for every system.

## Thanks

The glass is drawn by [rust-glass](https://github.com/MasterKPG/rust-glass), the icons come from [Lucide](https://lucide.dev).

## License

[MIT](LICENSE)
