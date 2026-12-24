//! What each widget draws. A widget gets the snapshot and its height, nothing else.

mod achievements;
mod calendar;
mod charts;
mod notes;
mod shares;
mod stat;

use gpui_kit::*;

use crate::app::Dashboard;
use crate::board::Widget;
use crate::stats::Snapshot;

pub use calendar::{Metric, metric_switch};
pub use stat::period;

pub fn render(widget: Widget, snapshot: &Snapshot, height: Pixels, dashboard: &Dashboard, cx: &mut Context<Dashboard>) -> AnyElement {
    match widget {
        Widget::Calendar => calendar::render(snapshot, dashboard, cx),
        Widget::Activity => charts::over_time(snapshot, dashboard.metric(), cx),
        Widget::Hours => charts::hours(snapshot, cx),
        Widget::Agents => shares::agents(snapshot, height, cx),
        Widget::Languages => shares::languages(snapshot, height, cx),
        Widget::Projects => shares::projects(snapshot, height, cx),
        Widget::Models => shares::models(snapshot, height, cx),
        Widget::Achievements => achievements::render(snapshot, height, cx),
        Widget::Recent => notes::recent(snapshot, height, cx),
        Widget::Perspective => notes::perspective(snapshot, cx),
        Widget::Manners => notes::manners(snapshot, cx),
        Widget::Stat(stat) => stat::render(stat, snapshot, cx),
    }
}

/// The chart over time follows the calendar's metric, so its card says which one it shows.
pub fn title(widget: Widget, snapshot: &Snapshot, dashboard: &Dashboard) -> SharedString {
    match (widget, snapshot.range) {
        (Widget::Activity, Some((from, to))) if from == to => "Prompts by hour".into(),
        (Widget::Activity, _) => format!("{} over time", dashboard.metric().label()).into(),
        _ => widget.title().into(),
    }
}

/// How many whole rows fit, so nothing is ever cut in half.
fn fitting(height: Pixels, row: f32, gap: f32) -> usize {
    ((f32::from(height) + gap) / (row + gap)).floor().max(1.) as usize
}

fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    use gpui_kit::component::ActiveTheme as _;
    div().text_xs().text_color(cx.theme().muted_foreground).truncate().child(text.into())
}
