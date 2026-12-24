use chrono::{Datelike, Days};
use rust_glass::prelude::*;

use super::{Metric, hint, nothing, quiet};
use crate::format;
use crate::stats::Snapshot;
use crate::theme;

// Longer periods are summed by week: a year of single days is only noise.
const DAILY: i64 = 60;
const TICKS: usize = 4;
const AXIS: f32 = 40.;
const LABELS: f32 = 20.;

pub fn over_time(ui: &mut Ui, snapshot: &Snapshot, metric: Metric) {
    let Some((from, to)) = snapshot.range else { return nothing(ui) };
    if from == to {
        return hours(ui, snapshot);
    }
    // The first days may hold sessions but none of this metric, and a long flat start says nothing.
    let busy = snapshot.days.range(from..=to).find(|(_, totals)| metric.of(totals) > 0);
    let Some(from) = busy.map(|(day, _)| *day) else { return nothing(ui) };
    let weekly = (to - from).num_days() > DAILY;
    let step = if weekly { 7 } else { 1 };
    let mut start = if weekly { from - Days::new(from.weekday().num_days_from_monday() as u64) } else { from };
    let mut points = Vec::new();
    while start <= to {
        let end = start + Days::new(step);
        let value: i64 = snapshot.days.range(start..end).map(|(_, totals)| metric.of(totals)).sum();
        points.push((start, value));
        start = end;
    }

    let top = round_top(points.iter().map(|(_, value)| *value).max().unwrap_or_default() as f64);
    let plot = axes(ui, top, TICKS);
    let gap = plot.width() / (points.len() - 1).max(1) as f32;
    let place = |index: usize| vec2(plot.min.x + index as f32 * gap, plot.max.y - (points[index].1 as f64 / top) as f32 * plot.height());
    let sky = theme::sky(ui.surface);
    fill_under(ui, plot, sky, |x| {
        let at = ((x - plot.min.x) / gap).clamp(0., (points.len() - 1) as f32);
        let index = (at as usize).min(points.len().saturating_sub(2));
        place(index).lerp(place((index + 1).min(points.len() - 1)), at - index as f32).y
    });
    for index in 1..points.len() {
        ui.painter().line(place(index - 1), place(index), 2., sky);
    }
    let shown = (plot.width() / 110.).clamp(2., 6.) as usize;
    for label in 0..shown {
        let index = (points.len() - 1) * label / (shown - 1);
        let align = [Align::Start, Align::Center, Align::End][(label > 0) as usize + (label == shown - 1) as usize];
        let x = place(index).x - [0., 40., 80.][(label > 0) as usize + (label == shown - 1) as usize];
        let rect = Rect::from_min_size(vec2(x, plot.max.y + 6.), vec2(80., 14.));
        quiet(ui).align(align).show(ui, rect, &points[index].0.format("%b %-d").to_string());
    }

    let id = ui.make_id("plot");
    let response = ui.interact(id, plot.expand2(vec2(gap.min(20.) / 2., 0.)), Sense::Hover);
    if let Some(pointer) = response.pointer.filter(|_| response.hovered) {
        let index = (((pointer.x - plot.min.x) / gap).round().max(0.) as usize).min(points.len() - 1);
        let (at, ink) = (place(index), ui.surface.text_color());
        let mut painter = ui.painter();
        painter.line(vec2(at.x, plot.min.y), vec2(at.x, plot.max.y), 1., ink.fade(0.35));
        painter.fill(Rect::from_center_size(at, vec2(12., 12.)), Corner::Capsule, Color::WHITE);
        painter.fill(Rect::from_center_size(at, vec2(8., 8.)), Corner::Capsule, sky);
        let (day, value) = points[index];
        let day = if weekly { format!("Week of {}", format::day(day)) } else { format::day(day) };
        let value = format!("{} {}", format::grouped(value), metric.label().to_lowercase());
        hint(ui, Rect::from_center_size(at, vec2(12., 12.)), &day, &[value]);
    }
}

pub fn hours(ui: &mut Ui, snapshot: &Snapshot) {
    let most = snapshot.hours.into_iter().max().unwrap_or_default();
    if most == 0 {
        return nothing(ui);
    }
    let top = round_top(most as f64);
    let plot = axes(ui, top, 2);
    let band = plot.width() / 24.;
    let sky = theme::sky(ui.surface);
    let every = if band >= 22. { 1 } else { 3 };
    let id = ui.make_id("plot");
    let response = ui.interact(id, plot, Sense::Hover);
    let hovered = response.pointer.filter(|_| response.hovered).map(|pointer| (((pointer.x - plot.min.x) / band) as usize).min(23));
    for (hour, count) in snapshot.hours.into_iter().enumerate() {
        let left = plot.min.x + hour as f32 * band;
        let height = (count as f64 / top) as f32 * plot.height();
        let bar = Rect { min: vec2(left + band * 0.14, plot.max.y - height), max: vec2(left + band * 0.86, plot.max.y) };
        if count > 0 {
            // Only the top is round: the rest of the shape is cut off at the baseline.
            let mut painter = ui.painter();
            painter.clip = painter.clip.intersect(Rect { min: bar.min - vec2(2., 2.), max: vec2(bar.max.x + 2., plot.max.y) });
            let color = if hovered.is_none_or(|hovered| hovered == hour) { sky } else { sky.fade(0.45) };
            painter.fill(Rect { min: bar.min, max: bar.max + vec2(0., 8.) }, (bar.width() * 0.3).min(6.), color);
        }
        if hour % every == 0 {
            let rect = Rect::from_min_size(vec2(left - 10., plot.max.y + 6.), vec2(band + 20., 14.));
            quiet(ui).align(Align::Center).show(ui, rect, &format!("{hour:02}"));
        }
        if hovered == Some(hour) {
            hint(ui, bar, &format!("{hour:02}:00 to {hour:02}:59"), &[format::count(count, "prompt")]);
        }
    }
}

/// Draws the value axis with its grid lines and returns the area left for the data.
fn axes(ui: &mut Ui, top: f64, ticks: usize) -> Rect {
    let area = ui.max_rect;
    let plot = Rect { min: area.min + vec2(AXIS, 7.), max: area.max - vec2(2., LABELS) };
    let line = ui.surface.separator_color();
    for tick in 0..=ticks {
        let y = plot.max.y - plot.height() * tick as f32 / ticks as f32;
        ui.painter().fill(Rect { min: vec2(plot.min.x, y - 0.5), max: vec2(plot.max.x, y + 0.5) }, 0., line);
        let label = Rect { min: vec2(area.min.x, y - 7.), max: vec2(plot.min.x - 8., y + 7.) };
        quiet(ui).align(Align::End).show(ui, label, &format::compact((top * tick as f64 / ticks as f64) as i64));
    }
    plot
}

// The brush has no polygons, so the area is a row of strips one pixel wide.
fn fill_under(ui: &mut Ui, plot: Rect, color: Color, height: impl Fn(f32) -> f32) {
    let scale = ui.ctx.pixels_per_point;
    let mut painter = ui.painter();
    for pixel in (plot.min.x * scale).round() as i32..(plot.max.x * scale).round() as i32 {
        let x = pixel as f32 / scale;
        let strip = Rect { min: vec2(x, height(x + 0.5 / scale)), max: vec2(x + 1. / scale, plot.max.y) };
        let strength = strip.height() / plot.height();
        painter.gradient(strip, 0., color.fade(0.08 + 0.34 * strength), color.fade(0.06), vec2(0., 1.));
    }
}

/// The nearest round top above `peak` that splits into whole steps.
fn round_top(peak: f64) -> f64 {
    let step = (peak / TICKS as f64).max(1.);
    let magnitude = 10f64.powf(step.log10().floor());
    let rounded = [1., 1.5, 2., 2.5, 3., 4., 5., 6., 8., 10.]
        .into_iter()
        .map(|factor| factor * magnitude)
        .find(|nice| *nice >= step && nice.fract() == 0.);
    rounded.unwrap_or(step.ceil()) * TICKS as f64
}

#[cfg(test)]
mod tests {
    use super::round_top;

    #[test]
    fn axes_end_on_round_numbers() {
        assert_eq!([0., 3., 142., 373., 98_000.].map(round_top), [4., 4., 160., 400., 100_000.]);
    }
}
