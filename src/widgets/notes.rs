use rust_glass::prelude::*;

use super::{Line, fitting, nothing, quiet};
use crate::format;
use crate::stats::Snapshot;

const ROW: f32 = 38.;
const GAP: f32 = 10.;

const LINES_PER_PAGE: i64 = 50;
const SHEET_MM: f64 = 0.1;
// 40 words a minute at about 7 words a line.
const TYPED_LINES_PER_HOUR: i64 = 340;
// About 587 thousand words at 1.33 tokens each.
const WAR_AND_PEACE: f64 = 780_000.;

pub fn recent(ui: &mut Ui, snapshot: &Snapshot) {
    if snapshot.recent.is_empty() {
        return nothing(ui);
    }
    let area = ui.max_rect;
    for (index, session) in snapshot.recent.iter().take(fitting(area.height(), ROW, GAP)).enumerate() {
        let title = if session.title.is_empty() { &session.project } else { &session.title };
        let detail = format!("{}, {}, {} lines", session.project, format::count(session.prompts, "prompt"), format::grouped(session.added));
        let rect = Rect::from_min_size(area.min + vec2(0., index as f32 * (ROW + GAP)), vec2(area.width(), ROW));
        let (upper, lower) = (Rect { min: rect.min, max: vec2(rect.max.x, rect.min.y + 20.) }, vec2(rect.min.x, rect.min.y + 22.));
        let lower = Rect { min: lower, max: rect.max };
        let tag = tag(ui, upper, session.agent.label());
        let ago = quiet(ui).align(Align::End).show(ui, lower, &format::ago(session.at));
        let before = |rect: Rect, taken: f32| Rect { min: rect.min, max: vec2(rect.max.x - taken - 10., rect.max.y) };
        Line::new(13.).weight(Weight::Medium).show(ui, before(upper, tag), title);
        quiet(ui).show(ui, before(lower, ago), &detail);
    }
}

/// A small capsule at the right end of `row`. Returns its width.
fn tag(ui: &mut Ui, row: Rect, label: &str) -> f32 {
    let layout = ui.layout_text(label, &TextStyle::new(11.).weight(Weight::Medium));
    let width = layout.size.x + 16.;
    let rect = Rect { min: vec2(row.max.x - width, row.min.y), max: row.max };
    let (fill, ink) = (ui.surface.fill_color(), ui.surface.text_color());
    let mut painter = ui.painter();
    painter.fill(rect, Corner::Capsule, fill);
    painter.text_centered(rect, &layout, ink, 1.);
    width
}

/// The same numbers, in units a person can picture.
pub fn perspective(ui: &mut Ui, snapshot: &Snapshot) {
    let totals = &snapshot.totals;
    let pages = totals.added / LINES_PER_PAGE;
    let stack = pages as f64 / 2. * SHEET_MM / 10.;
    facts(
        ui,
        [
            (format!("{} pages", format::compact(pages)), format!("of printed code, a {stack:.0} cm stack")),
            (format!("{} hours", format::compact(totals.added / TYPED_LINES_PER_HOUR)), "to type it at 40 words a minute".into()),
            (format!("{:.1} copies", totals.output as f64 / WAR_AND_PEACE), "of War and Peace, in tokens written".into()),
        ],
    );
}

pub fn manners(ui: &mut Ui, snapshot: &Snapshot) {
    let totals = &snapshot.totals;
    facts(
        ui,
        [
            (format::grouped(totals.thanks), "times you were polite".into()),
            (format::grouped(totals.swears), "times you were not".into()),
            (format::grouped(totals.interrupts), "times you cut them off".into()),
        ],
    );
}

fn facts(ui: &mut Ui, facts: [(String, String); 3]) {
    let area = ui.max_rect;
    let step = (area.height() - 42.) / 2.;
    for (index, (value, caption)) in facts.iter().enumerate() {
        let top = area.min + vec2(0., index as f32 * step);
        Line::new(18.).weight(Weight::Semibold).show(ui, Rect::from_min_size(top, vec2(area.width(), 24.)), value);
        quiet(ui).show(ui, Rect::from_min_size(top + vec2(0., 25.), vec2(area.width(), 17.)), caption);
    }
}
