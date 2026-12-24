//! The window: one board of widgets under one toolbar.

mod load;
mod toolbar;

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::grid_layout::{GridArea, GridItem, GridLayoutEvent, GridLayoutState, grid_layout};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::board::{Board, COLUMNS, Widget};
use crate::stats::{Filter, Period, Snapshot};
use crate::theme;
use crate::widgets::{self, Metric};

const ROW: f32 = 20.;
const GAP: f32 = 12.;
const HEADER: f32 = 24.;
const PADDING: f32 = 14.;

/// Where the data lives, and whether it is the made-up one.
#[derive(Clone)]
pub struct Space {
    pub folder: PathBuf,
    pub demo: bool,
}

pub struct Dashboard {
    space: Space,
    board: Board,
    grid: Entity<GridLayoutState>,
    editing: bool,
    filter: Filter,
    metric: Metric,
    snapshot: Option<Rc<Snapshot>>,
    problems: Vec<String>,
    syncing: bool,
    generation: usize,
    _loading: Option<Task<()>>,
    _syncing: Task<()>,
    _changes: Subscription,
}

impl Dashboard {
    pub fn new(space: Space, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let board = Board::load(&space.folder);
        let dark = board.dark.unwrap_or(matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark));
        theme::apply(dark, cx);
        let areas = board.areas.clone();
        let grid = cx.new(|cx| GridLayoutState::new(cx).cols(COLUMNS).draggable(false).resizable(false).default_areas(areas));
        let changes = cx.subscribe(&grid, |this, _, event: &GridLayoutEvent, cx| {
            if let GridLayoutEvent::Change(areas) = event {
                this.board.areas = areas.clone();
                this.board.save();
                cx.notify();
            }
        });
        let mut dashboard = Self {
            space,
            board,
            grid,
            editing: false,
            filter: Filter::default(),
            metric: Metric::default(),
            snapshot: None,
            problems: Vec::new(),
            syncing: false,
            generation: 0,
            _loading: None,
            _syncing: Task::ready(()),
            _changes: changes,
        };
        dashboard.reload(cx);
        dashboard.keep_syncing(cx);
        dashboard
    }

    pub fn metric(&self) -> Metric {
        self.metric
    }

    pub fn period(&self) -> Period {
        self.filter.period
    }

    pub fn set_metric(&mut self, metric: Metric, cx: &mut Context<Self>) {
        self.metric = metric;
        cx.notify();
    }

    pub fn set_period(&mut self, period: Period, cx: &mut Context<Self>) {
        self.filter.period = period;
        self.reload(cx);
    }

    pub fn set_editing(&mut self, editing: bool, cx: &mut Context<Self>) {
        self.editing = editing;
        self.grid.update(cx, |grid, cx| {
            grid.set_draggable(editing, cx);
            grid.set_resizable(editing, cx);
            grid.set_selected_item(None, cx);
        });
        cx.notify();
    }

    fn change_board(&mut self, change: impl FnOnce(&mut Board), cx: &mut Context<Self>) {
        change(&mut self.board);
        let areas = self.board.areas.clone();
        self.grid.update(cx, |grid, cx| grid.set_areas(areas, cx));
        // The grid closes gaps on its own, so its version is the one to keep.
        self.board.areas = self.grid.read(cx).areas().to_vec();
        self.board.save();
        cx.notify();
    }

    fn render_board(&self, snapshot: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement {
        let items: Vec<GridItem> = self
            .board
            .areas
            .iter()
            .filter_map(|area| Some((area, Widget::from_id(&area.id)?)))
            .map(|(area, widget)| {
                GridItem::new(widget.id())
                    .accessibility_label(widget.title())
                    .rounded(cx.theme().radius_lg)
                    .child(self.render_card(widget, area, snapshot, cx))
            })
            .collect();
        grid_layout("board", &self.grid, cx).accessibility_label("Widgets").row_height(rems(ROW / 16.)).gap(px(GAP)).items(items)
    }

    fn render_card(&self, widget: Widget, area: &GridArea, snapshot: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement {
        let height = area.row_span as f32 * (ROW + GAP) - GAP - 2. * PADDING - HEADER - 8. - 2.;
        let body = widgets::render(widget, snapshot, px(height), self, cx);
        let title = widgets::title(widget, snapshot, self);
        let theme = cx.theme();
        v_flex()
            .size_full()
            .p(px(PADDING))
            .gap_2()
            .overflow_hidden()
            .bg(theme.group_box)
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius_lg)
            .when(self.editing, |this| this.cursor_grab())
            .child(
                h_flex()
                    .h(px(HEADER))
                    .flex_shrink_0()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .min_w_0()
                            .gap_2()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child(Icon::new(widget.icon()).small().text_color(theme.chart_1))
                            .child(div().truncate().child(title)),
                    )
                    .when(widget == Widget::Calendar && !self.editing, |this| this.child(widgets::metric_switch(self.metric, cx)))
                    .when(self.editing, |this| {
                        this.child(
                            Button::new(SharedString::from(format!("remove-{}", widget.id())))
                                .ghost()
                                .xsmall()
                                .icon(IconName::X)
                                .tooltip("Remove from the board")
                                .on_click(cx.listener(move |this, _, _, cx| this.change_board(|board| board.toggle(widget), cx))),
                        )
                    }),
            )
            .child(div().flex_1().min_h_0().w_full().child(body))
    }

    fn render_waiting(&self, cx: &App) -> impl IntoElement {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_3()
            .text_color(cx.theme().muted_foreground)
            .child(Spinner::new().large().color(cx.theme().chart_1))
            .child("Reading what your agents have been up to")
    }
}

impl Render for Dashboard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let snapshot = self.snapshot.clone();
        v_flex().size_full().bg(cx.theme().background).text_color(cx.theme().foreground).child(self.render_toolbar(cx)).child(
            match snapshot {
                Some(snapshot) => div()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div().size_full().overflow_y_scrollbar().child(div().px_4().pb_4().pt_3().child(self.render_board(&snapshot, cx))),
                    )
                    .into_any_element(),
                None => div().flex_1().min_h_0().child(self.render_waiting(cx)).into_any_element(),
            },
        )
    }
}
