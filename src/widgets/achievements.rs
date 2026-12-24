use rust_glass::prelude::*;

use super::{Line, bar, fitting, icon, quiet};
use crate::format;
use crate::stats::{Achievement, Snapshot};
use crate::theme;

const ROW: f32 = 50.;
const GAP: f32 = 12.;
const GUTTER: f32 = 24.;
const NEXT_GOALS: usize = 4;

pub fn show(ui: &mut Ui, snapshot: &Snapshot) {
    let area = ui.max_rect;
    let visible = 2 * fitting(area.height(), ROW, GAP);
    // The nearest goals come first: they are what is worth chasing.
    let (unlocked, locked): (Vec<_>, Vec<_>) = snapshot.achievements.iter().partition(|achievement| achievement.unlocked());
    let (next, later) = locked.split_at(locked.len().min(NEXT_GOALS));
    let width = (area.width() - GUTTER) / 2.;
    for (index, achievement) in next.iter().copied().chain(unlocked).chain(later.iter().copied()).take(visible).enumerate() {
        let corner = vec2((index % 2) as f32 * (width + GUTTER), (index / 2) as f32 * (ROW + GAP));
        item(ui, Rect::from_min_size(area.min + corner, vec2(width, ROW)), achievement);
    }
}

fn item(ui: &mut Ui, rect: Rect, achievement: &Achievement) {
    let unlocked = achievement.unlocked();
    let badge = Rect::from_center_size(vec2(rect.min.x + 19., rect.center().y), vec2(38., 38.));
    let (fill, ink) = if unlocked {
        (theme::sky(ui.surface), theme::on_sky(ui.surface))
    } else {
        (ui.surface.fill_color(), ui.surface.secondary_color())
    };
    ui.painter().fill(badge, 12., fill);
    icon(ui, badge.center(), 18., achievement.icon, ink);
    let text = Rect { min: vec2(badge.max.x + 12., rect.min.y), max: rect.max };
    let row = |top: f32, height: f32| Rect::from_min_size(text.min + vec2(0., top), vec2(text.width(), height));
    let name = Line::new(13.).weight(Weight::Semibold);
    if unlocked {
        name.show(ui, row(6., 18.), achievement.name);
        quiet(ui).show(ui, row(26., 16.), achievement.goal);
        return;
    }
    let progress = format!("{} / {}", format::compact(achievement.value), format::compact(achievement.target));
    let taken = quiet(ui).align(Align::End).show(ui, row(0., 18.), &progress);
    let name_row = row(0., 18.);
    name.show(ui, Rect { min: name_row.min, max: vec2(name_row.max.x - taken - 10., name_row.max.y) }, achievement.name);
    bar(ui, row(23., 5.), achievement.progress());
    quiet(ui).show(ui, row(33., 16.), achievement.goal);
}
