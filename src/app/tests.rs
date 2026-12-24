//! Drives the window with a scripted pointer. No GPU and no real window needed.

use std::time::Duration;

use rust_glass::input::Event;
use rust_glass::prelude::*;
use tempfile::TempDir;

use super::{Dashboard, Space};
use crate::archive::{Agent, Archive};
use crate::board::{Area, Board, Stat, Widget};
use crate::demo;
use crate::stats::Period;
use crate::widgets::Metric;

struct Window {
    ctx: Context,
    dashboard: Dashboard,
    folder: TempDir,
    time: f64,
}

impl Window {
    fn open() -> Self {
        let folder = tempfile::tempdir().unwrap();
        demo::fill(&mut Archive::open(&folder.path().join("vibecoder.db")).unwrap()).unwrap();
        let space = Space { folder: folder.path().to_path_buf(), demo: true };
        let mut window = Self { ctx: Context::new(), dashboard: Dashboard::new(space), folder, time: 0. };
        window.dashboard.setup(&mut window.ctx);
        window.wait_for(|dashboard| dashboard.snapshot.is_some());
        window.rest();
        window
    }

    fn step(&mut self, events: &[Event]) {
        self.time += 1. / 60.;
        self.ctx.begin_frame(vec2(1280., 860.), 2., self.time, events);
        self.dashboard.update(&mut self.ctx, &FrameInfo::default());
        self.ctx.end_frame();
    }

    fn rest(&mut self) {
        (0..90).for_each(|_| self.step(&[]));
    }

    fn wait_for(&mut self, done: impl Fn(&Dashboard) -> bool) {
        for _ in 0..500 {
            self.step(&[]);
            if done(&self.dashboard) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the dashboard never got there");
    }

    fn drag(&mut self, from: Vec2, to: Vec2) {
        self.step(&[Event::PointerMoved(from)]);
        self.step(&[Event::PointerDown]);
        for part in 1..=10 {
            self.step(&[Event::PointerMoved(from.lerp(to, part as f32 / 10.))]);
        }
        self.step(&[Event::PointerUp]);
        self.rest();
    }

    fn click(&mut self, at: Vec2) {
        self.drag(at, at);
    }

    fn area(&self, widget: Widget) -> Area {
        self.dashboard.board.areas.iter().find(|area| area.id == widget.id()).unwrap().clone()
    }

    fn saved(&self) -> Vec<Area> {
        Board::load(self.folder.path()).areas
    }
}

const LINES: Widget = Widget::Stat(Stat::Lines);
const PROMPTS: Widget = Widget::Stat(Stat::Prompts);

#[test]
fn a_day_scopes_the_board_and_escape_brings_the_period_back() {
    let mut window = Window::open();
    // The third segment of the periods, then a cell in the middle of the calendar.
    window.click(vec2(158., 26.));
    assert_eq!(window.dashboard.filter.period, Period::Quarter);
    window.click(vec2(640., 200.));
    assert!(matches!(window.dashboard.filter.period, Period::Day(_)));
    window.step(&[Event::Key(rust_glass::input::Key::Escape)]);
    assert_eq!(window.dashboard.filter.period, Period::Quarter);
}

#[test]
fn the_metric_switch_and_the_agent_menu_work() {
    let mut window = Window::open();
    window.click(vec2(1132., 88.));
    assert_eq!(window.dashboard.metric, Metric::Tokens);
    let all = window.dashboard.snapshot.as_ref().unwrap().totals.sessions;
    window.click(vec2(364., 26.));
    // The menu opens over its button, with one row per agent.
    window.click(vec2(364., 70.));
    assert_eq!(window.dashboard.filter.agent, Some(Agent::Claude));
    window.wait_for(|dashboard| dashboard.snapshot.as_ref().is_some_and(|snapshot| snapshot.totals.sessions < all));
}

#[test]
fn customize_moves_resizes_and_removes_cards_and_saves_each_step() {
    let mut window = Window::open();
    window.dashboard.set_editing(true);
    window.rest();

    let (lines, prompts) = (window.area(LINES), window.area(PROMPTS));
    assert_eq!((lines.col, prompts.col), (0, 3));
    window.drag(vec2(100., 400.), vec2(420., 390.));
    assert_eq!((window.area(LINES).col, window.area(LINES).row), (3, prompts.row));
    assert_ne!(window.area(PROMPTS).row, prompts.row);

    window.dashboard.board.reset();
    window.rest();
    // The bottom right corner of the first card pulled over the second one.
    window.drag(vec2(306., 450.), vec2(620., 450.));
    assert_eq!(window.area(LINES).col_span, 6);
    assert_eq!(window.saved(), window.dashboard.board.areas);

    // The cross of the calendar, the first card on the board.
    window.click(vec2(1240., 84.));
    assert!(!window.dashboard.board.has(Widget::Calendar));
    assert!(window.saved().iter().all(|area| area.id != "calendar"));
}

#[test]
fn escape_puts_a_held_card_back() {
    let mut window = Window::open();
    window.dashboard.set_editing(true);
    window.rest();
    let before = window.dashboard.board.areas.clone();
    window.step(&[Event::PointerMoved(vec2(100., 400.))]);
    window.step(&[Event::PointerDown]);
    window.step(&[Event::PointerMoved(vec2(700., 700.))]);
    assert!(window.dashboard.held.is_some());
    window.step(&[Event::Key(rust_glass::input::Key::Escape)]);
    assert!(window.dashboard.held.is_none() && window.dashboard.editing);
    assert_eq!(window.dashboard.board.areas, before);
}

#[test]
fn an_untouched_board_draws_nothing_new() {
    let mut window = Window::open();
    window.rest();
    window.step(&[]);
    assert!(!window.ctx.wants_repaint() && window.ctx.repaint_deadline().is_none());
}
