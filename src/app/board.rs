use rust_glass::accessibility::Role;
use rust_glass::animation::Spring2d;
use rust_glass::context::Cursor;
use rust_glass::input::Key;
use rust_glass::prelude::*;
use rust_glass::widgets::scroll::{scroll_offset, set_scroll_offset};

use super::{Dashboard, MARGIN, TOOLBAR};
use crate::board::{Area, COLUMNS, Widget, settle};
use crate::stats::Snapshot;
use crate::theme;
use crate::widgets::{self, Action, Line};

const ROW: f32 = 20.;
const GAP: f32 = 12.;
const HEADER: f32 = 24.;
const PADDING: f32 = 16.;
const SCROLL: &str = "cards";

/// A card under the pointer in Customize mode, with the board as it would become.
pub(super) struct Held {
    widget: Widget,
    resizing: bool,
    /// What to take off the pointer to get the card's corner, or its size.
    grab: Vec2,
    areas: Vec<Area>,
}

/// Turns grid cells into points.
#[derive(Clone, Copy)]
struct Grid {
    column: f32,
}

impl Grid {
    fn new(width: f32) -> Self {
        Self { column: (width + GAP) / COLUMNS as f32 }
    }

    fn step(self) -> Vec2 {
        vec2(self.column, ROW + GAP)
    }

    fn position(self, area: &Area) -> Vec2 {
        vec2(area.col as f32, area.row as f32)
    }

    fn span(self, area: &Area) -> Vec2 {
        vec2(area.col_span as f32, area.row_span as f32)
    }

    fn rect(self, origin: Vec2, position: Vec2, span: Vec2) -> Rect {
        let step = self.step();
        let scale = |cells: Vec2| vec2(cells.x * step.x, cells.y * step.y);
        Rect::from_min_size(origin + scale(position), scale(span) - vec2(GAP, GAP))
    }

    fn cells(self, points: Vec2) -> Vec2 {
        vec2(points.x / self.step().x, points.y / self.step().y)
    }
}

impl Dashboard {
    pub(super) fn show_board(&mut self, ctx: &mut Context, snapshot: &Snapshot) {
        region(ctx, "board", ctx.screen, |ui| {
            if self.held.is_some() {
                scroll_near_edges(ui);
            }
            let width = ui.available_width() - 2. * MARGIN;
            ScrollArea::new().id(SCROLL).insets(TOOLBAR + 8., MARGIN).content_width(width).fade(TOOLBAR, 0.).show(ui, |ui| {
                self.show_cards(ui, snapshot);
            });
        });
    }

    fn show_cards(&mut self, ui: &mut Ui, snapshot: &Snapshot) {
        let origin = ui.max_rect.min;
        let grid = Grid::new(ui.max_rect.width());
        self.follow_pointer(ui, grid, origin);
        let mut areas = self.held.as_ref().map_or_else(|| self.board.areas.clone(), |held| held.areas.clone());
        let bottom = areas.iter().map(Area::bottom).max().unwrap_or_default();
        ui.reserve(vec2(0., bottom as f32 * (ROW + GAP) - GAP));
        // The held card is drawn last, above the ones that make room for it.
        let held = self.held.as_ref().map(|held| held.widget.id());
        areas.sort_by_key(|area| held == Some(area.id.as_str()));
        for area in &areas {
            let Some(widget) = Widget::from_id(&area.id) else { continue };
            let rect = self.place(ui, widget, area, grid, origin);
            if rect.expand(theme::card().shadow_radius).intersects(&ui.clip.intersect(ui.ctx.screen)) {
                self.show_card(ui, widget, rect, snapshot);
            }
        }
    }

    /// Cards glide between places on springs. The held one stays with the pointer.
    fn place(&self, ui: &mut Ui, widget: Widget, area: &Area, grid: Grid, origin: Vec2) -> Rect {
        let id = Id::new(("card", widget.id()));
        let (mut position, mut span) = (None, None);
        if let Some(held) = self.held.as_ref().filter(|held| held.widget == widget) {
            let at = grid.cells(ui.ctx.pointer_or(origin) - origin - held.grab);
            let smallest = widget.smallest();
            let slot = if held.resizing { &mut span } else { &mut position };
            *slot = Some(if held.resizing { at.max(vec2(smallest.0 as f32, smallest.1 as f32)) } else { at });
        }
        let position = glide(ui.ctx, id.with("position"), grid.position(area), position);
        let span = glide(ui.ctx, id.with("span"), grid.span(area), span);
        grid.rect(origin, position, span)
    }

    fn show_card(&mut self, ui: &mut Ui, widget: Widget, rect: Rect, snapshot: &Snapshot) {
        let id = Id::new(("card", widget.id()));
        let surface = ui.glass(id, rect, theme::CARD_CORNER, theme::card(), false);
        let inner = rect.shrink(PADDING);
        let action = ui.in_rect(widget.id(), inner, |ui| {
            ui.surface = surface;
            let action = self.show_header(ui, widget, snapshot);
            let body = Rect { min: inner.min + vec2(0., HEADER + 8.), max: inner.max };
            let selected = ui.in_rect("body", body, |ui| widgets::show(widget, ui, snapshot, self.metric, self.filter.period));
            action.or(selected)
        });
        if self.editing {
            self.show_handles(ui, widget, rect, surface);
        } else if let Some(action) = action {
            self.act(action);
        }
    }

    fn show_header(&self, ui: &mut Ui, widget: Widget, snapshot: &Snapshot) -> Option<Action> {
        let header = Rect::from_min_size(ui.max_rect.min, vec2(ui.max_rect.width(), HEADER));
        let ink = theme::sky(ui.surface);
        widgets::icon(ui, vec2(header.min.x + 8., header.center().y), 16., widget.icon(), ink);
        let title = Rect { min: header.min + vec2(24., 0.), max: header.max };
        Line::new(13.).weight(Weight::Medium).color(ui.surface.secondary_color()).show(
            ui,
            title,
            &widgets::title(widget, snapshot, self.metric),
        );
        (widget == Widget::Calendar && !self.editing).then(|| widgets::metric_switch(ui, header, self.metric)).flatten()
    }

    /// Customize mode: the card itself moves, its corner resizes, the cross removes.
    fn show_handles(&mut self, ui: &mut Ui, widget: Widget, rect: Rect, surface: Surface) {
        let id = Id::new(("card", widget.id()));
        let body = ui.interact(id.with("move"), rect, Sense::Drag);
        let corner = Rect::from_center_size(rect.max - vec2(14., 14.), vec2(32., 32.));
        let resize = ui.interact(id.with("resize"), corner, Sense::Drag);
        let cross = Rect::from_center_size(vec2(rect.max.x - 24., rect.min.y + 24.), vec2(24., 24.));
        let remove = ui.interact(id.with("remove"), cross, Sense::Click);
        if body.hovered {
            ui.ctx.cursor = Cursor::Grab;
        }
        if resize.hovered || resize.held {
            ui.ctx.cursor = Cursor::ResizeHorizontal;
        }
        if remove.hovered {
            ui.ctx.cursor = Cursor::Pointer;
        }
        if let Some(node) = ui.access(remove.id, Role::Button, cross) {
            node.label(format!("Remove {}", widget.title()));
        }
        ui.ctx.focusable(remove.id);
        let (quiet, fill) = (surface.secondary_color(), surface.strong_fill_color());
        let grip = if resize.hovered || resize.held { theme::sky(surface) } else { quiet };
        let mut painter = ui.painter();
        painter.fill(cross, Corner::Capsule, if remove.hovered { Color::RED } else { fill });
        painter.icon(cross.center(), 13., Icon::Close, if remove.hovered { Color::WHITE } else { surface.text_color() });
        let quarter = std::f32::consts::FRAC_PI_2;
        painter.arc(rect.max - vec2(theme::CARD_CORNER, theme::CARD_CORNER), theme::CARD_CORNER - 7., 3., 0.3, quarter - 0.6, grip, grip);
        if remove.clicked() {
            self.held = None;
            self.board.toggle(widget);
            self.board.save();
        } else if let Some(pointer) = ui.ctx.input.pointer.filter(|_| body.pressed || resize.pressed) {
            let areas = self.board.areas.clone();
            let grab = if resize.pressed { pointer - ui.max_rect.min - rect.size() - vec2(GAP, GAP) } else { pointer - rect.min };
            self.held = Some(Held { widget, resizing: resize.pressed, grab, areas });
        }
    }

    fn follow_pointer(&mut self, ui: &mut Ui, grid: Grid, origin: Vec2) {
        let Some(held) = &mut self.held else { return };
        if ui.ctx.input.take_key(Key::Escape) {
            self.held = None;
            return;
        }
        let at = grid.cells(ui.ctx.pointer_or(origin) - origin - held.grab);
        let mut areas = self.board.areas.clone();
        if let Some(area) = areas.iter_mut().find(|area| area.id == held.widget.id()) {
            let cell = |value: f32, most: usize| (value.round().max(0.) as usize).min(most);
            if held.resizing {
                let smallest = held.widget.smallest();
                area.col_span = cell(at.x, COLUMNS - area.col).max(smallest.0);
                area.row_span = cell(at.y, 40).max(smallest.1);
            } else {
                area.col = cell(at.x, COLUMNS - area.col_span);
                area.row = cell(at.y, usize::MAX);
            }
        }
        settle(&mut areas, Some(held.widget.id()));
        held.areas = areas;
        if !ui.ctx.input.down {
            self.board.areas = std::mem::take(&mut held.areas);
            self.board.save();
            self.held = None;
        }
    }
}

// Moves the point under `id` towards `target`, or puts it at `fixed` at once.
fn glide(ctx: &mut Context, id: Id, target: Vec2, fixed: Option<Vec2>) -> Vec2 {
    let new = ctx.try_get::<Spring2d>(id).is_none().then_some(target);
    if let Some(at) = fixed.or(new) {
        ctx.set(id, Spring2d::new(at));
        return at;
    }
    ctx.animate_vec2(id, target, Tuning::SMOOTH).value()
}

// A card held at the top or the bottom of the window pulls the board along.
fn scroll_near_edges(ui: &mut Ui) {
    let Some(pointer) = ui.ctx.input.pointer else { return };
    let screen = ui.ctx.screen;
    let above = (screen.min.y + TOOLBAR + 24. - pointer.y).max(0.);
    let below = (pointer.y - screen.max.y + 48.).max(0.);
    if above + below > 0. {
        let offset = scroll_offset(ui, SCROLL);
        let speed = (below - above) * 12. * ui.ctx.dt;
        set_scroll_offset(ui, SCROLL, vec2(offset.x, offset.y + speed));
        ui.ctx.request_repaint();
    }
}
