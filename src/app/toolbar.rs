use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _, Toggle, ToggleGroup, ToggleVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Side, Sizable, TitleBar, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::Dashboard;
use crate::archive::Agent;
use crate::board::Widget;
use crate::stats::Period;
use crate::{theme, widgets};

const PERIODS: [Period; 5] = [Period::Week, Period::Month, Period::Quarter, Period::Year, Period::All];

impl Dashboard {
    pub(super) fn render_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        TitleBar::new().child(
            h_flex()
                .w_full()
                .pr_3()
                .gap_2()
                .child(div().font_weight(FontWeight::SEMIBOLD).pr_2().child("Vibecoder"))
                .child(self.render_periods(cx))
                .child(self.render_agents(cx))
                .child(div().flex_1())
                .when(!self.problems.is_empty(), |this| this.child(self.render_problems()))
                .when(self.syncing, |this| this.child(div().text_xs().text_color(cx.theme().muted_foreground).child("Syncing")))
                .when(self.editing, |this| this.child(self.render_widget_menu(cx)))
                .child(self.render_edit(cx))
                .child(self.render_theme(cx)),
        )
    }

    fn render_periods(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let dashboard = cx.entity().downgrade();
        let current = self.filter.period;
        let periods = PERIODS.map(|period| {
            let label = widgets::period(period);
            Toggle::new(label.clone()).px_2().label(label).checked(period == current)
        });
        h_flex()
            .gap_2()
            .child(ToggleGroup::new("period").single().segmented().outline().small().children(periods).on_click(move |checked, _, cx| {
                let Some(index) = checked.iter().position(|checked| *checked) else { return };
                dashboard.update(cx, |dashboard, cx| dashboard.set_period(PERIODS[index], cx)).ok();
            }))
            .when(matches!(current, Period::Day(_)), |this| {
                this.child(
                    Button::new("day")
                        .primary()
                        .small()
                        .icon(IconName::X)
                        .label(widgets::period(current))
                        .tooltip("Back to all time")
                        .on_click(cx.listener(|this, _, _, cx| this.set_period(Period::All, cx))),
                )
            })
    }

    fn render_agents(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let dashboard = cx.entity().downgrade();
        let current = self.filter.agent;
        Button::new("agent").outline().small().dropdown_caret(true).label(current.map_or("All agents", Agent::label)).dropdown_menu(
            move |menu, _, _| {
                let choices = std::iter::once(None).chain(Agent::ALL.map(Some));
                choices.fold(menu, |menu, agent| {
                    let dashboard = dashboard.clone();
                    let item = PopupMenuItem::new(agent.map_or("All agents", Agent::label)).checked(agent == current);
                    menu.item(item.on_click(move |_, _, cx| {
                        dashboard
                            .update(cx, |dashboard, cx| {
                                dashboard.filter.agent = agent;
                                dashboard.reload(cx);
                            })
                            .ok();
                    }))
                })
            },
        )
    }

    fn render_problems(&self) -> impl IntoElement {
        Button::new("problems")
            .ghost()
            .small()
            .icon(IconName::CircleAlert)
            .label("Some logs were skipped")
            .tooltip(self.problems.join("\n"))
    }

    fn render_widget_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let dashboard = cx.entity().downgrade();
        let present: Vec<Widget> = Widget::ALL.into_iter().filter(|widget| self.board.has(*widget)).collect();
        Button::new("widgets").outline().small().icon(IconName::Plus).label("Widgets").dropdown_menu(move |menu, _, _| {
            let reset = dashboard.clone();
            let menu = Widget::ALL.into_iter().fold(menu.scrollable(true).max_h(px(480.)).check_side(Side::Right), |menu, widget| {
                let dashboard = dashboard.clone();
                let item = PopupMenuItem::new(widget.title()).icon(widget.icon()).checked(present.contains(&widget));
                menu.item(item.on_click(move |_, _, cx| {
                    dashboard.update(cx, |dashboard, cx| dashboard.change_board(|board| board.toggle(widget), cx)).ok();
                }))
            });
            menu.separator().item(PopupMenuItem::new("Reset the board").icon(IconName::RotateCcw).on_click(move |_, _, cx| {
                reset.update(cx, |dashboard, cx| dashboard.change_board(|board| board.reset(), cx)).ok();
            }))
        })
    }

    fn render_edit(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let editing = self.editing;
        Button::new("edit")
            .small()
            .map(|button| {
                if editing {
                    button.primary().icon(IconName::Check).label("Done")
                } else {
                    button.outline().icon(IconName::LayoutDashboard).label("Customize")
                }
            })
            .on_click(cx.listener(move |this, _, _, cx| this.set_editing(!editing, cx)))
    }

    fn render_theme(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        Button::new("theme")
            .ghost()
            .small()
            .icon(if dark { IconName::Sun } else { IconName::Moon })
            .tooltip(if dark { "Light theme" } else { "Dark theme" })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.board.dark = Some(!dark);
                this.board.save();
                theme::apply(!dark, cx);
            }))
    }
}
