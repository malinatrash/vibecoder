//! The window: a board of glass cards that scrolls under a glass toolbar.

mod board;
mod frame;
mod load;
#[cfg(test)]
mod tests;
mod toolbar;

use std::path::PathBuf;
use std::rc::Rc;

use rust_glass::input::Key;
use rust_glass::prelude::*;
use rust_glass::winit;

use crate::board::Board;
use crate::stats::{Filter, Period, Snapshot};
use crate::theme;
use crate::wallpaper::Wallpaper;
use crate::widgets::{Action, Metric};

use board::Held;
use frame::Frame;
use load::{Loaded, Loader};

const MARGIN: f32 = 16.;
const TOOLBAR: f32 = 52.;

/// Where the data lives, and whether it is the made-up one.
#[derive(Clone)]
pub struct Space {
    pub folder: PathBuf,
    pub demo: bool,
}

pub struct Dashboard {
    space: Space,
    board: Board,
    held: Option<Held>,
    editing: bool,
    filter: Filter,
    /// The period to come back to after looking at a single day.
    before_day: Period,
    metric: Metric,
    snapshot: Option<Rc<Snapshot>>,
    problems: Vec<String>,
    syncing: bool,
    loader: Loader,
    wallpaper: Wallpaper,
    frame: Frame,
    system_dark: bool,
}

impl Dashboard {
    pub fn new(space: Space) -> Self {
        Self {
            board: Board::load(&space.folder),
            loader: Loader::new(space.clone()),
            space,
            held: None,
            editing: false,
            filter: Filter::default(),
            before_day: Period::default(),
            metric: Metric::default(),
            snapshot: None,
            problems: Vec::new(),
            syncing: false,
            wallpaper: Wallpaper::default(),
            frame: Frame::default(),
            system_dark: true,
        }
    }

    pub fn ready(&self) -> bool {
        self.snapshot.is_some()
    }

    pub fn set_dark(&mut self, dark: bool, ctx: &mut Context) {
        self.board.dark = Some(dark);
        theme::apply(dark, ctx);
    }

    pub fn set_editing(&mut self, editing: bool) {
        self.editing = editing;
        self.held = None;
    }

    fn set_filter(&mut self, filter: Filter) {
        if !matches!(self.filter.period, Period::Day(_)) {
            self.before_day = self.filter.period;
        }
        self.filter = filter;
        self.loader.request(filter);
    }

    fn set_period(&mut self, period: Period) {
        self.set_filter(Filter { period, ..self.filter });
    }

    fn leave_day(&mut self) {
        self.set_period(self.before_day);
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Metric(metric) => self.metric = metric,
            Action::Day(day) if self.filter.period == Period::Day(day) => self.leave_day(),
            Action::Day(day) => self.set_period(Period::Day(day)),
        }
    }

    fn collect(&mut self) {
        while let Some(loaded) = self.loader.take() {
            match loaded {
                Loaded::Synced(problems) => {
                    self.syncing = false;
                    self.problems = problems;
                    self.loader.request(self.filter);
                }
                // An empty archive during the first sync is not an empty life.
                Loaded::Snapshot(_, Ok(snapshot)) if snapshot.days.is_empty() && self.syncing => {}
                Loaded::Snapshot(_, Ok(snapshot)) => self.snapshot = Some(Rc::new(*snapshot)),
                Loaded::Snapshot(_, Err(error)) => self.problems = vec![format!("{error:#}")],
            }
        }
    }

    fn show_waiting(&self, ctx: &mut Context) {
        region(ctx, "waiting", Rect::from_center_size(ctx.screen.center(), vec2(320., 80.)), |ui| {
            ui.align = Align::Center;
            ui.add(Spinner::new());
            ui.secondary("Reading what your agents have been up to");
        });
    }
}

impl App for Dashboard {
    fn window_created(&mut self, window: &winit::window::Window) {
        self.frame = Frame::new(window);
        self.system_dark = window.theme() != Some(winit::window::Theme::Light);
    }

    fn setup(&mut self, ctx: &mut Context) {
        theme::install(ctx);
        theme::apply(self.board.dark.unwrap_or(self.system_dark), ctx);
        self.loader.wake_with(ctx.waker());
        self.loader.request(self.filter);
        if !self.space.demo {
            self.syncing = true;
            self.loader.keep_syncing();
        }
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        self.collect();
        self.wallpaper.show(ctx);
        match self.snapshot.clone() {
            Some(snapshot) => self.show_board(ctx, &snapshot),
            None => self.show_waiting(ctx),
        }
        self.show_toolbar(ctx);
        if ctx.input.take_key(Key::Escape) {
            match self.filter.period {
                _ if self.editing => self.set_editing(false),
                Period::Day(_) => self.leave_day(),
                _ => {}
            }
        }
    }
}
