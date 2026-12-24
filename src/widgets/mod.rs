//! What each widget draws. A widget gets a glass surface to draw on and the snapshot, nothing else.

mod achievements;
mod calendar;
mod charts;
mod notes;
mod shares;
mod stat;

use chrono::NaiveDate;
use rust_glass::accessibility::Role;
use rust_glass::paint::Feather;
use rust_glass::prelude::*;

use crate::board::Widget;
use crate::stats::{Period, Snapshot};
use crate::theme;

pub use calendar::{Metric, metric_switch};

/// What a click inside a widget asks the board to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Metric(Metric),
    Day(NaiveDate),
}

pub fn show(widget: Widget, ui: &mut Ui, snapshot: &Snapshot, metric: Metric, period: Period) -> Option<Action> {
    match widget {
        Widget::Calendar => return calendar::show(ui, snapshot, metric, period),
        Widget::Activity => charts::over_time(ui, snapshot, metric),
        Widget::Hours => charts::hours(ui, snapshot),
        Widget::Agents => shares::agents(ui, snapshot),
        Widget::Languages => shares::languages(ui, snapshot),
        Widget::Projects => shares::projects(ui, snapshot),
        Widget::Models => shares::models(ui, snapshot),
        Widget::Achievements => achievements::show(ui, snapshot),
        Widget::Recent => notes::recent(ui, snapshot),
        Widget::Perspective => notes::perspective(ui, snapshot),
        Widget::Manners => notes::manners(ui, snapshot),
        Widget::Stat(stat) => stat::show(stat, ui, snapshot),
    }
    None
}

/// The chart over time follows the calendar's metric, so its card says which one it shows.
pub fn title(widget: Widget, snapshot: &Snapshot, metric: Metric) -> String {
    match (widget, snapshot.range) {
        (Widget::Activity, Some((from, to))) if from == to => "Prompts by hour".into(),
        (Widget::Activity, _) => format!("{} over time", metric.label()),
        _ => widget.title().into(),
    }
}

/// One line of text in a rectangle. What does not fit fades out at the end.
#[derive(Clone, Copy)]
pub struct Line {
    style: TextStyle,
    color: Option<Color>,
    align: Align,
}

impl Line {
    pub fn new(size: f32) -> Self {
        Self { style: TextStyle::new(size), color: None, align: Align::Start }
    }

    pub fn weight(mut self, weight: Weight) -> Self {
        self.style.weight = weight;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Draws `text` and returns the width it took.
    pub fn show(self, ui: &mut Ui, rect: Rect, text: &str) -> f32 {
        let layout = ui.layout_text(text, &self.style);
        let color = self.color.unwrap_or(ui.surface.text_color());
        let free = (rect.width() - layout.size.x).max(0.);
        let shift = match self.align {
            Align::Start => 0.,
            Align::Center => free / 2.,
            Align::End => free,
        };
        let at = vec2(rect.min.x + shift, rect.center().y - layout.size.y / 2.);
        let mut painter = ui.painter();
        if layout.size.x > rect.width() + 0.5 {
            let mask = painter.add_mask(rect.expand2(vec2(0., 4.)), 0., false, Feather { right: 20., ..Feather::default() });
            painter.with_mask(mask, |painter| painter.text(at, &layout, color));
        } else {
            painter.text(at, &layout, color);
        }
        let id = ui.next_id();
        if let Some(node) = ui.access(id, Role::Label, rect) {
            node.label(text);
        }
        layout.size.x.min(rect.width())
    }
}

/// Small secondary text.
fn quiet(ui: &Ui) -> Line {
    Line::new(12.).color(ui.surface.secondary_color())
}

pub fn icon(ui: &mut Ui, center: Vec2, size: f32, icon: lucide_icons::Icon, color: Color) {
    let layout = ui.layout_text(&char::from(icon).to_string(), &TextStyle::new(size).mono());
    ui.painter().text_centered(Rect::from_center_size(center, vec2(size, size)), &layout, color, 1.);
}

/// The width a fitted segmented control takes, for placing it before it is drawn.
pub fn segments_width(ui: &mut Ui, labels: &[&str], scale: f32) -> f32 {
    let style = TextStyle::new(12.8 * scale).weight(Weight::Semibold);
    labels.iter().map(|label| ui.layout_text(label, &style).size.x + 36. * scale).sum()
}

fn nothing(ui: &mut Ui) {
    let area = ui.max_rect;
    quiet(ui).align(Align::Center).show(ui, area, "Nothing in this period");
}

/// A thin bar filled up to `share` of its width.
fn bar(ui: &mut Ui, rect: Rect, share: f32) {
    let (track, sky) = (ui.surface.fill_color(), theme::sky(ui.surface));
    let filled = (rect.width() * share.clamp(0., 1.)).max(rect.height());
    let mut painter = ui.painter();
    painter.fill(rect, Corner::Capsule, track);
    if share > 0. {
        painter.fill(Rect::from_min_size(rect.min, vec2(filled, rect.height())), Corner::Capsule, sky);
    }
}

/// How many whole rows fit, so nothing is ever cut in half.
fn fitting(height: f32, row: f32, gap: f32) -> usize {
    ((height + gap) / (row + gap)).floor().max(1.) as usize
}

/// A glass note next to what the pointer is on: a heading and a few lines.
fn hint(ui: &mut Ui, anchor: Rect, heading: &str, lines: &[String]) {
    let ctx = &mut *ui.ctx;
    let bold = ctx.text.layout(heading, &TextStyle::new(12.).weight(Weight::Semibold));
    let rest = ctx.text.layout(&lines.join("\n"), &TextStyle::new(12.));
    let height = bold.size.y + if lines.is_empty() { 0. } else { rest.size.y + 3. };
    let size = vec2(bold.size.x.max(rest.size.x) + 26., height + 18.);
    let mut center = vec2(anchor.center().x, anchor.min.y - 8. - size.y / 2.);
    if center.y - size.y / 2. < 8. {
        center.y = anchor.max.y + 8. + size.y / 2.;
    }
    let rect = Rect::from_center_size(center, size).clamp_inside(ctx.screen.shrink(8.)).snap(ctx.pixels_per_point);
    let id = Id::new("hint");
    let layer = ctx.layer(id, Order::Tooltip);
    let mut glass = Glass::new(rect, 14., ctx.theme.thick);
    let surface = ctx.prepare_glass(id, &mut glass, false).surface();
    let mut painter = ctx.painter(layer, Rect::EVERYTHING);
    painter.glass(&glass);
    let at = rect.min + vec2(13., 9.);
    painter.text(at, &bold, surface.text_color());
    if !lines.is_empty() {
        painter.text(at + vec2(0., bold.size.y + 3.), &rest, surface.secondary_color());
    }
}
