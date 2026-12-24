#![cfg_attr(windows, windows_subsystem = "windows")]

mod agents;
mod app;
mod archive;
mod board;
mod demo;
mod format;
mod image;
mod screenshot;
mod stats;
mod theme;
mod wallpaper;
mod widgets;

use anyhow::{Error, Result};
use rust_glass::Options;

use app::{Dashboard, Space};
use archive::Archive;
use stats::{Filter, Snapshot};

fn main() -> Result<()> {
    #[cfg(windows)]
    attach_console();
    let has = |flag: &str| std::env::args().any(|argument| argument == flag);
    let space = if has("--demo") { demo_space()? } else { Space { folder: archive::folder(), demo: false } };
    if has("--stats") {
        return print_stats(&space);
    }
    if has("--screenshot") {
        return screenshot::take(space);
    }
    let options = Options {
        title: "Vibecoder".into(),
        size: (1280., 860.),
        min_size: (960., 600.),
        icon: image::window_icon(),
        ..Options::default()
    };
    rust_glass::run(options, Dashboard::new(space)).map_err(Error::msg)
}

/// A windowed program on Windows has no console, so `--stats` borrows the caller's.
#[cfg(windows)]
fn attach_console() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: the call takes no pointers, and failing without a console is fine.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}

// Every demo starts from scratch in its own temporary folder.
fn demo_space() -> Result<Space> {
    let folder = std::env::temp_dir().join(format!("vibecoder-demo-{}", std::process::id()));
    demo::fill(&mut Archive::open(&folder.join("vibecoder.db"))?)?;
    Ok(Space { folder, demo: true })
}

fn print_stats(space: &Space) -> Result<()> {
    let mut archive = Archive::open(&space.folder.join("vibecoder.db"))?;
    if !space.demo {
        for problem in agents::sync(&dirs::home_dir().unwrap_or_default(), &mut archive) {
            eprintln!("{problem}");
        }
    }
    let snapshot = Snapshot::load(archive.connection(), Filter::default())?;
    for share in &snapshot.agents {
        let totals = share.totals;
        println!(
            "{:12}  {:>14}  {:>14}  {:>12} lines  {:>8} tokens",
            share.agent.label(),
            format::count(totals.sessions, "session"),
            format::count(totals.prompts, "prompt"),
            format::grouped(totals.added),
            format::compact(totals.tokens),
        );
    }
    Ok(())
}
