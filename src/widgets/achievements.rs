use gpui_kit::component::progress::Progress;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{fitting, quiet};
use crate::format;
use crate::stats::{Achievement, Snapshot};

const ROW: f32 = 50.;
const GAP: f32 = 12.;
const NEXT_GOALS: usize = 4;

pub fn render(snapshot: &Snapshot, height: Pixels, cx: &App) -> AnyElement {
    let visible = 2 * fitting(height, ROW, GAP);
    // The nearest goals come first: they are what is worth chasing.
    let (unlocked, locked): (Vec<_>, Vec<_>) = snapshot.achievements.iter().partition(|achievement| achievement.unlocked());
    let (next, later) = locked.split_at(locked.len().min(NEXT_GOALS));
    let items = next.iter().copied().chain(unlocked).chain(later.iter().copied()).take(visible).map(|achievement| item(achievement, cx));
    div().w_full().grid().grid_cols(2).gap_x(px(20.)).gap_y(px(GAP)).children(items.collect::<Vec<_>>()).into_any_element()
}

fn item(achievement: &Achievement, cx: &App) -> Div {
    let theme = cx.theme();
    let unlocked = achievement.unlocked();
    h_flex()
        .h(px(ROW))
        .min_w_0()
        .gap_3()
        .child(
            div()
                .size(px(36.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme.radius)
                .bg(if unlocked { theme.primary } else { theme.muted })
                .child(Icon::new(achievement.icon).small().text_color(if unlocked {
                    theme.primary_foreground
                } else {
                    theme.muted_foreground
                })),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    h_flex()
                        .justify_between()
                        .gap_2()
                        .child(div().min_w_0().truncate().text_sm().font_weight(FontWeight::MEDIUM).child(achievement.name))
                        .when(!unlocked, |this| {
                            this.child(
                                quiet(format!("{} / {}", format::compact(achievement.value), format::compact(achievement.target)), cx)
                                    .flex_shrink_0(),
                            )
                        }),
                )
                .when(!unlocked, |this| this.child(Progress::new(achievement.name).xsmall().value(achievement.progress())))
                .child(quiet(achievement.goal, cx)),
        )
}
