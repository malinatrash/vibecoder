#![cfg_attr(windows, windows_subsystem = "windows")]

mod agents;
mod app;
mod archive;
mod board;
mod demo;
mod format;
#[cfg(feature = "screenshot")]
mod screenshot;
mod stats;
mod theme;
mod widgets;

use anyhow::Result;
use gpui_kit::component::TitleBar;
use gpui_kit::*;

use app::{Dashboard, Space};
use archive::Archive;
use stats::{Filter, Snapshot};

fn main() -> Result<()> {
    let has = |flag: &str| std::env::args().any(|argument| argument == flag);
    let space = if has("--demo") { demo_space()? } else { Space { folder: archive::folder(), demo: false } };
    if has("--stats") {
        return print_stats(&space);
    }
    #[cfg(feature = "screenshot")]
    if has("--screenshot") {
        screenshot::run(space);
        return Ok(());
    }
    run(space);
    Ok(())
}

fn run(space: Space) {
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(size(px(1280.), px(860.)), cx)),
            window_min_size: Some(size(px(960.), px(600.))),
            app_id: Some("vibecoder".into()),
            ..TitleBar::window_options()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            window.set_window_title("Vibecoder");
            cx.new(|cx| Dashboard::new(space, window, cx))
        })
        .expect("window failed to open");
        cx.activate(true);
    });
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
