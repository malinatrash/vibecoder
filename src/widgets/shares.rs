use gpui_kit::component::progress::Progress;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::*;

use super::{fitting, quiet};
use crate::format;
use crate::stats::{Share, Snapshot};

const ROW: f32 = 30.;
const GAP: f32 = 8.;

struct Row {
    name: SharedString,
    value: i64,
    label: String,
    hint: SharedString,
}

pub fn agents(snapshot: &Snapshot, height: Pixels, cx: &App) -> AnyElement {
    let rows = snapshot.agents.iter().map(|share| Row {
        name: share.agent.label().into(),
        value: share.totals.sessions,
        label: format::count(share.totals.sessions, "session"),
        hint: format!(
            "{}, {} lines, {} tokens",
            format::count(share.totals.prompts, "prompt"),
            format::grouped(share.totals.added),
            format::compact(share.totals.tokens)
        )
        .into(),
    });
    list("agents", rows.collect(), height, cx)
}

pub fn languages(snapshot: &Snapshot, height: Pixels, cx: &App) -> AnyElement {
    let rows = snapshot.languages.iter().map(|share| row(share, " lines", format!("{} lines removed", format::grouped(share.detail))));
    list("languages", rows.collect(), height, cx)
}

pub fn projects(snapshot: &Snapshot, height: Pixels, cx: &App) -> AnyElement {
    let rows = snapshot.projects.iter().filter(|share| share.value > 0);
    let rows = rows.map(|share| row(share, " lines", format::count(share.detail, "prompt")));
    list("projects", rows.collect(), height, cx)
}

pub fn models(snapshot: &Snapshot, height: Pixels, cx: &App) -> AnyElement {
    let rows = snapshot.models.iter().map(|share| {
        // Codex reports one total per thread, without the output share.
        let hint = if share.detail > 0 { format!("{} written by the model", format::compact(share.detail)) } else { "Total only".into() };
        row(share, " tokens", hint)
    });
    list("models", rows.collect(), height, cx)
}

fn row(share: &Share, unit: &str, hint: String) -> Row {
    Row { name: share.name.clone().into(), value: share.value, label: format!("{}{unit}", format::compact(share.value)), hint: hint.into() }
}

fn list(id: &'static str, rows: Vec<Row>, height: Pixels, cx: &App) -> AnyElement {
    if rows.is_empty() {
        return quiet("Nothing in this period", cx).into_any_element();
    }
    let largest = rows.iter().map(|row| row.value).max().unwrap_or(1).max(1) as f32;
    let visible = fitting(height, ROW, GAP);
    let rows = rows.into_iter().take(visible).enumerate().map(|(index, row)| {
        let hint = SharedString::from(format!("{}: {}", row.name, row.hint));
        v_flex()
            .id((id, index))
            .h(px(ROW))
            .justify_between()
            .child(
                h_flex()
                    .justify_between()
                    .gap_3()
                    .text_sm()
                    .child(div().min_w_0().truncate().child(row.name))
                    .child(div().flex_shrink_0().text_color(cx.theme().muted_foreground).child(row.label)),
            )
            .child(Progress::new((id, index)).xsmall().value(row.value as f32 / largest * 100.))
            .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
    });
    v_flex().w_full().gap(px(GAP)).children(rows).into_any_element()
}
