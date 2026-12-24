use chrono::{Datelike, Days};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::chart::{AreaChart, BarChart};
use gpui_kit::*;

use super::{Metric, quiet};
use crate::format;
use crate::stats::Snapshot;

// Longer periods are summed by week: a year of single days is only noise.
const DAILY: i64 = 60;

pub fn over_time(snapshot: &Snapshot, metric: Metric, cx: &App) -> AnyElement {
    let Some((from, to)) = snapshot.range else { return quiet("Nothing in this period", cx).into_any_element() };
    if from == to {
        return hours(snapshot, cx);
    }
    let weekly = (to - from).num_days() > DAILY;
    let step = if weekly { 7 } else { 1 };
    let mut start = if weekly { from - Days::new(from.weekday().num_days_from_monday() as u64) } else { from };
    let mut points = Vec::new();
    while start <= to {
        let end = start + Days::new(step);
        let value: i64 = snapshot.days.range(start..end).map(|(_, totals)| metric.of(totals)).sum();
        points.push((start, value as f64));
        start = end;
    }
    let top = round_top(points.iter().map(|(_, value)| *value).fold(0., f64::max));
    let sky = cx.theme().chart_1;
    AreaChart::new(points)
        .id("over-time")
        .x(|(day, _)| SharedString::from(day.format("%b %-d").to_string()))
        .y(|(_, value)| *value)
        .name(metric.label())
        .stroke(sky)
        .fill(sky.opacity(0.12))
        .linear()
        .y_axis(true)
        .y_tick_count(TICKS)
        .y_domain(0., top)
        .y_padding(0., 0.)
        .y_tick_format(|value| format::compact(value as i64))
        .x_tick_count(6)
        .appear(false)
        .tooltip_title(move |(day, _)| if weekly { format!("Week of {}", format::day(*day)) } else { format::day(*day) }.into())
        .tooltip_value(|_, _, value| format::grouped(value as i64).into())
        .into_any_element()
}

const TICKS: usize = 5;

/// The nearest round top above `peak` that splits into four whole steps.
fn round_top(peak: f64) -> f64 {
    let step = (peak / (TICKS - 1) as f64).max(1.);
    let magnitude = 10f64.powf(step.log10().floor());
    let rounded = [1., 1.5, 2., 2.5, 3., 4., 5., 6., 8., 10.]
        .into_iter()
        .map(|factor| factor * magnitude)
        .find(|nice| *nice >= step && nice.fract() == 0.);
    rounded.unwrap_or(step.ceil()) * (TICKS - 1) as f64
}

pub fn hours(snapshot: &Snapshot, cx: &App) -> AnyElement {
    let sky = cx.theme().chart_1;
    BarChart::new(snapshot.hours.into_iter().enumerate().collect::<Vec<_>>())
        .id("hours")
        .band(|(hour, _)| SharedString::from(format!("{hour:02}")))
        .value(|(_, count)| *count as f64)
        .name("Prompts")
        .fill(move |_, _, _, _| sky)
        .corner_radii(Corners { top_left: px(4.), top_right: px(4.), bottom_left: px(0.), bottom_right: px(0.) })
        .tick_margin(3)
        .value_axis(true)
        .value_tick_count(2)
        .value_tick_format(|value| format::compact(value as i64))
        .grid_dashed(false)
        .appear(false)
        .tooltip_title(|(hour, _)| format!("{hour:02}:00 to {hour:02}:59").into())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::round_top;

    #[test]
    fn axes_end_on_round_numbers() {
        assert_eq!([0., 3., 142., 373., 98_000.].map(round_top), [4., 4., 160., 400., 100_000.]);
    }
}
