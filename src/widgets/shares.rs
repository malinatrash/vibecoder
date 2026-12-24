use rust_glass::prelude::*;

use super::{Line, bar, fitting, hint, nothing};
use crate::format;
use crate::stats::{Share, Snapshot};

const ROW: f32 = 30.;
const GAP: f32 = 8.;

struct Row {
    name: String,
    value: i64,
    label: String,
    hint: String,
}

pub fn agents(ui: &mut Ui, snapshot: &Snapshot) {
    let rows = snapshot.agents.iter().map(|share| Row {
        name: share.agent.label().into(),
        value: share.totals.sessions,
        label: format::count(share.totals.sessions, "session"),
        hint: format!(
            "{}, {} lines, {} tokens",
            format::count(share.totals.prompts, "prompt"),
            format::grouped(share.totals.added),
            format::compact(share.totals.tokens)
        ),
    });
    list(ui, rows.collect());
}

pub fn languages(ui: &mut Ui, snapshot: &Snapshot) {
    let rows = snapshot.languages.iter().map(|share| row(share, " lines", format!("{} lines removed", format::grouped(share.detail))));
    list(ui, rows.collect());
}

pub fn projects(ui: &mut Ui, snapshot: &Snapshot) {
    let rows = snapshot.projects.iter().filter(|share| share.value > 0);
    list(ui, rows.map(|share| row(share, " lines", format::count(share.detail, "prompt"))).collect());
}

pub fn models(ui: &mut Ui, snapshot: &Snapshot) {
    let rows = snapshot.models.iter().map(|share| {
        // Codex reports one total per thread, without the output share.
        let hint = if share.detail > 0 { format!("{} written by the model", format::compact(share.detail)) } else { "Total only".into() };
        row(share, " tokens", hint)
    });
    list(ui, rows.collect());
}

fn row(share: &Share, unit: &str, hint: String) -> Row {
    Row { name: share.name.clone(), value: share.value, label: format!("{}{unit}", format::compact(share.value)), hint }
}

fn list(ui: &mut Ui, rows: Vec<Row>) {
    if rows.is_empty() {
        return nothing(ui);
    }
    let area = ui.max_rect;
    let largest = rows.iter().map(|row| row.value).max().unwrap_or(1).max(1) as f32;
    for (index, row) in rows.iter().take(fitting(area.height(), ROW, GAP)).enumerate() {
        let rect = Rect::from_min_size(area.min + vec2(0., index as f32 * (ROW + GAP)), vec2(area.width(), ROW));
        let text = Rect { min: rect.min, max: vec2(rect.max.x, rect.min.y + 18.) };
        let label = Line::new(13.).color(ui.surface.secondary_color()).align(Align::End).show(ui, text, &row.label);
        Line::new(13.).weight(Weight::Medium).show(ui, Rect { min: text.min, max: vec2(text.max.x - label - 10., text.max.y) }, &row.name);
        bar(ui, Rect { min: vec2(rect.min.x, rect.max.y - 5.), max: rect.max }, row.value as f32 / largest);
        let id = ui.make_id(index);
        if ui.interact(id, rect.expand2(vec2(0., GAP / 2.)), Sense::Hover).hovered {
            hint(ui, rect, &row.name, std::slice::from_ref(&row.hint));
        }
    }
}
