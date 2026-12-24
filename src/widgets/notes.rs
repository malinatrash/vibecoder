use gpui_kit::component::tag::Tag;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::*;

use super::{fitting, quiet};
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

pub fn recent(snapshot: &Snapshot, height: Pixels, cx: &App) -> AnyElement {
    let rows = snapshot.recent.iter().take(fitting(height, ROW, GAP)).map(|session| {
        let title = if session.title.is_empty() { session.project.clone() } else { session.title.clone() };
        let detail = format!("{}, {}, {} lines", session.project, format::count(session.prompts, "prompt"), format::grouped(session.added));
        h_flex()
            .h(px(ROW))
            .gap_3()
            .justify_between()
            .child(v_flex().flex_1().min_w_0().child(div().truncate().text_sm().child(title)).child(quiet(detail, cx)))
            .child(
                v_flex()
                    .flex_shrink_0()
                    .items_end()
                    .child(Tag::secondary().xsmall().child(session.agent.label()))
                    .child(quiet(format::ago(session.at), cx)),
            )
    });
    v_flex().w_full().gap(px(GAP)).children(rows).into_any_element()
}

/// The same numbers, in units a person can picture.
pub fn perspective(snapshot: &Snapshot, cx: &App) -> AnyElement {
    let totals = &snapshot.totals;
    let pages = totals.added / LINES_PER_PAGE;
    let stack = pages as f64 / 2. * SHEET_MM / 10.;
    facts(
        [
            (format!("{} pages", format::compact(pages)), format!("of printed code, a {stack:.0} cm stack")),
            (format!("{} hours", format::compact(totals.added / TYPED_LINES_PER_HOUR)), "to type it at 40 words a minute".into()),
            (format!("{:.1} copies", totals.output as f64 / WAR_AND_PEACE), "of War and Peace, in tokens written".into()),
        ],
        cx,
    )
}

pub fn manners(snapshot: &Snapshot, cx: &App) -> AnyElement {
    let totals = &snapshot.totals;
    facts(
        [
            (format::grouped(totals.thanks), "times you were polite".into()),
            (format::grouped(totals.swears), "times you were not".into()),
            (format::grouped(totals.interrupts), "times you cut them off".into()),
        ],
        cx,
    )
}

fn facts(facts: [(String, String); 3], cx: &App) -> AnyElement {
    let ink = cx.theme().foreground;
    v_flex()
        .size_full()
        .justify_between()
        .children(facts.map(|(value, caption)| {
            v_flex()
                .child(div().text_lg().line_height(px(24.)).font_weight(FontWeight::SEMIBOLD).text_color(ink).child(value))
                .child(quiet(caption, cx))
        }))
        .into_any_element()
}
