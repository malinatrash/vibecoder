use chrono::{Datelike, Days, Local, NaiveDate};
use rust_glass::accessibility::{Action as Request, Role};
use rust_glass::context::Cursor;
use rust_glass::prelude::*;

use super::{Action, hint, quiet, segments_width};
use crate::format;
use crate::stats::{Period, Snapshot, Totals};
use crate::theme;

const GAP: f32 = 3.;
const GUTTER: f32 = 32.;
const MONTHS: f32 = 18.;
const LEGEND: f32 = 26.;
const SWITCH: f32 = 0.82;
/// A year, and up to a second one when the window is wide enough.
const WEEKS: (usize, usize) = (53, 106);

/// What a cell's shade and the chart over time stand for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Metric {
    #[default]
    Prompts,
    Lines,
    Tokens,
    Shipped,
}

impl Metric {
    pub const ALL: [Metric; 4] = [Self::Prompts, Self::Lines, Self::Tokens, Self::Shipped];

    pub fn label(self) -> &'static str {
        match self {
            Self::Prompts => "Prompts",
            Self::Lines => "Lines",
            Self::Tokens => "Tokens",
            Self::Shipped => "Shipped",
        }
    }

    pub fn of(self, totals: &Totals) -> i64 {
        match self {
            Self::Prompts => totals.prompts,
            Self::Lines => totals.added,
            Self::Tokens => totals.tokens,
            Self::Shipped => totals.ships(),
        }
    }
}

/// Sits at the right end of the calendar's header.
pub fn metric_switch(ui: &mut Ui, header: Rect, metric: Metric) -> Option<Action> {
    let labels = Metric::ALL.map(Metric::label);
    let current = Metric::ALL.iter().position(|item| *item == metric).unwrap_or_default();
    let mut selected = current;
    let size = vec2(segments_width(ui, &labels, SWITCH), 34. * SWITCH);
    let area = Rect::from_min_size(vec2(header.max.x - size.x, header.center().y - size.y / 2.), size);
    let thumb = theme::thumb(ui.surface);
    ui.in_rect("metric", area, |ui| ui.add(Segmented::new(&mut selected, &labels).scale(SWITCH).fit().thumb_color(thumb)));
    (selected != current).then(|| Action::Metric(Metric::ALL[selected]))
}

/// The grid of cells: where it starts, how large a cell is and which day comes first.
struct Cells {
    origin: Vec2,
    size: f32,
    weeks: usize,
    first: NaiveDate,
}

impl Cells {
    fn new(area: Rect, today: NaiveDate) -> Self {
        let width = area.width() - GUTTER;
        let by_width = (width + GAP) / WEEKS.0 as f32 - GAP;
        let by_height = (area.height() - MONTHS - LEGEND + GAP) / 7. - GAP;
        let size = by_width.min(by_height).max(4.);
        let weeks = (((width + GAP) / (size + GAP) + 0.01) as usize).clamp(WEEKS.0, WEEKS.1);
        let monday = today - Days::new(today.weekday().num_days_from_monday() as u64);
        let spare = area.height() - MONTHS - LEGEND - 7. * (size + GAP) + GAP;
        Self {
            origin: area.min + vec2(GUTTER, MONTHS + (spare / 2.).max(0.)),
            size,
            weeks,
            first: monday - Days::new(7 * (weeks as u64 - 1)),
        }
    }

    fn day(&self, week: usize, weekday: usize) -> NaiveDate {
        self.first + Days::new((week * 7 + weekday) as u64)
    }

    fn rect(&self, week: usize, weekday: usize) -> Rect {
        let pitch = self.size + GAP;
        Rect::from_min_size(self.origin + vec2(week as f32 * pitch, weekday as f32 * pitch), vec2(self.size, self.size))
    }

    fn all(&self) -> Rect {
        self.rect(0, 0).union(self.rect(self.weeks - 1, 6))
    }

    fn under(&self, point: Vec2) -> Option<(usize, usize)> {
        let cell = |distance: f32| (distance >= 0.).then_some((distance / (self.size + GAP)) as usize);
        let week = cell(point.x - self.origin.x).filter(|week| *week < self.weeks)?;
        Some((week, cell(point.y - self.origin.y).filter(|weekday| *weekday < 7)?))
    }
}

pub fn show(ui: &mut Ui, snapshot: &Snapshot, metric: Metric, period: Period) -> Option<Action> {
    let area = ui.max_rect;
    let today = Local::now().date_naive();
    let cells = Cells::new(area, today);
    let levels = Levels::new(snapshot.days.range(cells.first..).map(|(_, totals)| metric.of(totals)));
    let totals = |day: NaiveDate| snapshot.days.get(&day).copied().unwrap_or_default();
    let (surface, ink) = (ui.surface, ui.surface.text_color());
    let corner = (cells.size * 0.26).clamp(2., 6.);
    let mut clicked = None;
    for (week, weekday) in (0..cells.weeks).flat_map(|week| (0..7).map(move |weekday| (week, weekday))) {
        let day = cells.day(week, weekday);
        if day > today {
            continue;
        }
        let (rect, totals) = (cells.rect(week, weekday), totals(day));
        ui.painter().fill(rect, corner, theme::heat(levels.of(metric.of(&totals)), surface));
        if period == Period::Day(day) {
            ui.painter().stroke(rect.expand(0.5), corner, 2., ink);
        }
        let id = ui.make_id(day.num_days_from_ce());
        if let Some(node) = ui.access(id, Role::Button, rect) {
            node.label(format!("{}: {}", format::day(day), format::count(totals.prompts, "prompt"))).selected(period == Period::Day(day));
            clicked = clicked.or(ui.ctx.access_requested(id, &Request::Click).then_some(day));
        }
    }
    labels(ui, &cells);
    legend(ui, area);

    let id = ui.make_id("cells");
    let response = ui.interact(id, cells.all(), Sense::Click);
    let under = response.pointer.filter(|_| response.hovered).and_then(|point| cells.under(point));
    if let Some((week, weekday)) = under.filter(|(week, weekday)| cells.day(*week, *weekday) <= today) {
        let (day, rect) = (cells.day(week, weekday), cells.rect(week, weekday));
        ui.ctx.cursor = Cursor::Pointer;
        ui.painter().stroke(rect.expand(0.5), corner, 1.5, ink);
        hint(ui, rect, &day.format("%A, %b %-d, %Y").to_string(), &summary(&totals(day)));
        clicked = clicked.or(response.clicked().then_some(day));
    }
    clicked.map(Action::Day)
}

fn summary(totals: &Totals) -> Vec<String> {
    if *totals == Totals::default() {
        return vec!["A day off".into()];
    }
    vec![
        format::count(totals.prompts, "prompt"),
        format!("{} lines written", format::grouped(totals.added)),
        format!("{} tokens", format::compact(totals.tokens)),
        format!("{} shipped", format::grouped(totals.ships())),
    ]
}

// A month is named above the week that holds its first day.
fn labels(ui: &mut Ui, cells: &Cells) {
    for week in 0..cells.weeks.saturating_sub(2) {
        let first = (0..7).map(|weekday| cells.day(week, weekday)).find(|day| day.day() == 1);
        if let Some(day) = first {
            let name = if day.month() == 1 { day.format("%Y") } else { day.format("%b") };
            let rect = cells.rect(week, 0);
            quiet(ui).show(ui, Rect::from_min_size(vec2(rect.min.x, rect.min.y - MONTHS), vec2(48., 14.)), &name.to_string());
        }
    }
    for (weekday, name) in [(0, "Mon"), (2, "Wed"), (4, "Fri"), (6, "Sun")] {
        let rect = cells.rect(0, weekday);
        quiet(ui).show(ui, Rect { min: vec2(rect.min.x - GUTTER, rect.min.y), max: vec2(rect.min.x, rect.max.y) }, name);
    }
}

fn legend(ui: &mut Ui, area: Rect) {
    let row = Rect { min: vec2(area.min.x, area.max.y - 16.), max: area.max };
    quiet(ui).show(ui, row, "Pick a day to see only that day");
    let more = quiet(ui).align(Align::End).show(ui, row, "More");
    let surface = ui.surface;
    let start = row.max.x - more - 6. - 5. * 14.;
    for level in 0..5 {
        let cell = Rect::from_center_size(vec2(start + 5.5 + level as f32 * 14., row.center().y), vec2(11., 11.));
        ui.painter().fill(cell, 3., theme::heat(level, surface));
    }
    quiet(ui).align(Align::End).show(ui, Rect { min: row.min, max: vec2(start - 6., row.max.y) }, "Less");
}

/// Quartiles of the busy days, so one heroic day does not wash out the rest.
struct Levels([i64; 3]);

impl Levels {
    fn new(values: impl Iterator<Item = i64>) -> Self {
        let mut values: Vec<i64> = values.filter(|value| *value > 0).collect();
        values.sort_unstable();
        Self([1, 2, 3].map(|quarter| values.get(values.len() * quarter / 4).copied().unwrap_or(i64::MAX)))
    }

    fn of(&self, value: i64) -> usize {
        if value <= 0 { 0 } else { 1 + self.0.iter().filter(|step| value >= **step).count() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_split_busy_days_into_quarters() {
        let levels = Levels::new([0, 1, 2, 3, 4, 5, 6, 7, 1000].into_iter());
        assert_eq!([0, 1, 2, 3, 5, 7, 1000].map(|value| levels.of(value)), [0, 1, 1, 2, 3, 4, 4]);
        assert_eq!(Levels::new([].into_iter()).of(0), 0);
    }

    #[test]
    fn the_last_week_holds_today_and_every_cell_finds_itself() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        for width in [700., 1200., 2400.] {
            let cells = Cells::new(rect(10., 20., width, 220.), today);
            assert_eq!(cells.day(cells.weeks - 1, 3), today);
            assert!(cells.all().max.x <= 10. + width + 0.1);
            assert_eq!(cells.under(cells.rect(17, 5).center()), Some((17, 5)));
        }
    }
}
