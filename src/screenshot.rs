//! `--screenshot out.png [--light] [--customize] [--size 1280x860] [--pointer 640x200]`: the board without a window.

use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context as _, Error, Result};
use rust_glass::App as _;
use rust_glass::headless::Headless;
use rust_glass::input::Event;
use rust_glass::vec2;

use crate::app::{Dashboard, Space};
use crate::image;

const SCALE: f32 = 2.;

pub fn take(space: Space) -> Result<()> {
    let arguments: Vec<String> = std::env::args().collect();
    let has = |flag: &str| arguments.iter().any(|argument| argument == flag);
    let value = |flag: &str| arguments.iter().position(|argument| argument == flag).and_then(|index| arguments.get(index + 1));
    let pair = |flag: &str| value(flag).and_then(|pair| pair.split_once('x')).and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
    let path = value("--screenshot").context("--screenshot needs a path")?;
    let (width, height): (f32, f32) = pair("--size").unwrap_or((1280., 860.));
    let (width, height) = ((width * SCALE) as u32, (height * SCALE) as u32);

    let mut window = Headless::new(width, height, SCALE).map_err(Error::msg)?;
    let mut dashboard = Dashboard::new(space);
    dashboard.setup(&mut window.ctx);
    dashboard.set_dark(!has("--light"), &mut window.ctx);
    dashboard.set_editing(has("--customize"));
    while !dashboard.ready() {
        sleep(Duration::from_millis(20));
        window.step(&mut dashboard, 0.02, &[]);
    }
    if let Some((x, y)) = pair("--pointer") {
        window.step(&mut dashboard, 0.02, &[Event::PointerMoved(vec2(x, y))]);
    }
    window.settle(&mut dashboard, 3.);
    image::save(path, width, height, &window.pixels())
}
