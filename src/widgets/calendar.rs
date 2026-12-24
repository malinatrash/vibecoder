use chrono::{Datelike, Days, Local, NaiveDate};
use gpui_kit::component::button::{Toggle, ToggleGroup, ToggleVariants as _};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::quiet;
use crate::app::Dashboard;
use crate::format;
use crate::stats::{Period, Snapshot, Totals};
use crate::theme;

const WEEKS: u64 = 53;
const GUTTER: Pixels = px(30.);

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

pub fn metric_switch(metric: Metric, cx: &mut Context<Dashboard>) -> impl IntoElement {
    let dashboard = cx.entity().downgrade();
    ToggleGroup::new("metric")
        .single()
        .segmented()
        .outline()
        .xsmall()
        .children(Metric::ALL.map(|item| Toggle::new(item.label()).px_2().label(item.label()).checked(item == metric)))
        .on_click(move |checked, _, cx| {
            // A click on the active item clears the group, which means no change here.
            let Some(index) = checked.iter().position(|checked| *checked) else { return };
            dashboard.update(cx, |dashboard, cx| dashboard.set_metric(Metric::ALL[index], cx)).ok();
        })
}

pub fn render(snapshot: &Snapshot, dashboard: &Dashboard, cx: &mut Context<Dashboard>) -> AnyElement {
    let metric = dashboard.metric();
    let today = Local::now().date_naive();
    let monday = today - Days::new(today.weekday().num_days_from_monday() as u64);
    let first = monday - Days::new(7 * (WEEKS - 1));
    let levels = Levels::new(snapshot.days.range(first..).map(|(_, totals)| metric.of(totals)));
    let selected = match dashboard.period() {
        Period::Day(day) => Some(day),
        _ => None,
    };
    let weeks = (0..WEEKS).map(|week| {
        let start = first + Days::new(7 * week);
        let cells = (0..7).map(|offset| {
            let day = start + Days::new(offset);
            let totals = snapshot.days.get(&day).copied().unwrap_or_default();
            cell(day, totals, levels.of(metric.of(&totals)), day <= today, selected == Some(day), cx)
        });
        v_flex().flex_1().min_w_0().max_w(px(22.)).gap(px(3.)).child(month(start, week)).children(cells.collect::<Vec<_>>())
    });
    let weeks: Vec<Div> = weeks.collect();
    v_flex()
        .size_full()
        .justify_between()
        .child(h_flex().w_full().items_end().gap(px(3.)).child(weekdays(cx)).children(weeks))
        .child(legend(cx))
        .into_any_element()
}

fn cell(day: NaiveDate, totals: Totals, level: usize, past: bool, selected: bool, cx: &mut Context<Dashboard>) -> AnyElement {
    let square = div().w_full().aspect_square().rounded(px(3.));
    if !past {
        return square.into_any_element();
    }
    let ink = cx.theme().foreground;
    let background = theme::heat(level, cx);
    square
        .id(("day", day.num_days_from_ce() as usize))
        .role(Role::Button)
        .aria_label(format!("{}: {}", format::day(day), format::count(totals.prompts, "prompt")))
        .bg(background)
        .cursor_pointer()
        .border_1()
        .border_color(if selected { ink } else { background })
        .hover(move |style| style.border_color(ink))
        .tooltip(move |window, cx| Tooltip::element(move |_, cx| summary(day, &totals, cx)).build(window, cx))
        .on_click(cx.listener(move |dashboard, _, _, cx| {
            dashboard.set_period(if selected { Period::All } else { Period::Day(day) }, cx);
        }))
        .into_any_element()
}

fn summary(day: NaiveDate, totals: &Totals, cx: &App) -> Div {
    let lines = [
        format::count(totals.prompts, "prompt"),
        format!("{} lines written", format::grouped(totals.added)),
        format!("{} tokens", format::compact(totals.tokens)),
        format!("{} shipped", format::grouped(totals.ships())),
    ];
    v_flex()
        .text_xs()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(day.format("%A, %b %-d, %Y").to_string()))
        .when(*totals == Totals::default(), |this| this.child(quiet("A day off", cx)))
        .when(*totals != Totals::default(), |this| this.children(lines))
}

// A month is named above the week that holds its first day.
fn month(start: NaiveDate, week: u64) -> Div {
    let first = (0..7).map(|offset| start + Days::new(offset)).find(|day| day.day() == 1);
    let label = first.filter(|_| week + 2 < WEEKS).map(|day| day.format("%b").to_string()).unwrap_or_default();
    div().h(px(16.)).text_xs().whitespace_nowrap().child(label)
}

fn weekdays(cx: &App) -> Div {
    let names = ["Mon", "", "Wed", "", "Fri", "", "Sun"];
    v_flex()
        .w(GUTTER)
        .flex_shrink_0()
        .h_full()
        .gap(px(3.))
        .pt(px(19.))
        .children(names.map(|name| div().flex_1().flex().items_center().child(quiet(name, cx))))
}

fn legend(cx: &App) -> Div {
    h_flex().w_full().justify_between().child(quiet("Pick a day to see only that day", cx)).child(
        h_flex()
            .gap(px(3.))
            .child(quiet("Less", cx).mr_1())
            .children((0..5).map(|level| div().size(px(11.)).rounded(px(3.)).bg(theme::heat(level, cx))))
            .child(quiet("More", cx).ml_1()),
    )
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
    use super::Levels;

    #[test]
    fn levels_split_busy_days_into_quarters() {
        let levels = Levels::new([0, 1, 2, 3, 4, 5, 6, 7, 1000].into_iter());
        assert_eq!([0, 1, 2, 3, 5, 7, 1000].map(|value| levels.of(value)), [0, 1, 1, 2, 3, 4, 4]);
        assert_eq!(Levels::new([].into_iter()).of(0), 0);
    }
}
