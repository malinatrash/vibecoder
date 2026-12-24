use rust_glass::prelude::*;

use super::{Dashboard, MARGIN, TOOLBAR};
use crate::archive::Agent;
use crate::board::Widget;
use crate::format;
use crate::stats::{Filter, Period};
use crate::theme;
use crate::widgets::segments_width;

const PERIODS: [(Period, &str); 5] =
    [(Period::Week, "7d"), (Period::Month, "30d"), (Period::Quarter, "90d"), (Period::Year, "Year"), (Period::All, "All")];

impl Dashboard {
    /// Glass controls that float over the board. There is no bar behind them.
    pub(super) fn show_toolbar(&mut self, ctx: &mut Context) {
        let row = rect(MARGIN, 0., ctx.screen.width() - 2. * MARGIN, TOOLBAR);
        let id = Id::new("toolbar");
        let layer = ctx.layer(id, Order::Bar);
        // Registered first, so it only feels the pointer where no control does.
        let empty = ctx.interact(
            id.with("empty"),
            Rect { min: ctx.screen.min, max: vec2(ctx.screen.max.x, 34.) },
            Rect::EVERYTHING,
            layer,
            Sense::Hover,
        );
        self.frame.set_draggable(empty.hovered);
        let lights = ctx.animate(id.with("lights"), self.frame.lights(), Tuning::SMOOTH);
        let mut ui = Ui::new(ctx, layer, id, row);
        ui.row_in_rect("left", Rect { min: row.min + vec2(lights, 0.), max: row.max }, |ui| {
            self.show_period(ui);
            self.show_agents(ui);
        });
        ui.in_rect("right", Rect::from_center_size(row.center(), vec2(row.width(), 36.)), |ui| {
            ui.horizontal_right(|ui| {
                self.show_state(ui);
                if self.editing {
                    self.show_widgets(ui);
                }
                self.show_buttons(ui);
            });
        });
    }

    /// A picked day takes the place of the periods until it is dismissed.
    fn show_period(&mut self, ui: &mut Ui) {
        if let Period::Day(day) = self.filter.period {
            let button = ui.add(Button::new(&format::day(day)).icon(Icon::Close).prominent().id(Id::new("day")));
            if button.on_hover_text(ui, "Back to the whole period").clicked() {
                self.leave_day();
            }
            return;
        }
        let labels = PERIODS.map(|(_, label)| label);
        let current = PERIODS.iter().position(|(period, _)| *period == self.filter.period).unwrap_or_default();
        let mut selected = current;
        glass_segments(ui, &mut selected, &labels);
        if selected != current {
            self.set_period(PERIODS[selected].0);
        }
    }

    fn show_agents(&mut self, ui: &mut Ui) {
        let current = self.filter.agent;
        let mut picked = None;
        let menu = MenuButton::new(current.map_or("All agents", Agent::label)).chevron().menu_width(210.).show(ui, |ui| {
            for agent in std::iter::once(None).chain(Agent::ALL.map(Some)) {
                if ui.add(MenuItem::new(agent.map_or("All agents", Agent::label)).checked(agent == current)).clicked() {
                    picked = Some(agent);
                }
            }
        });
        if let Some(agent) = picked {
            ui.ctx.set_popup(menu.id, false);
            self.set_filter(Filter { agent, ..self.filter });
        }
    }

    fn show_state(&self, ui: &mut Ui) {
        if !self.problems.is_empty() {
            ui.icon_button(Icon::Warning).on_hover_text(ui, &format!("Some logs were skipped\n{}", self.problems.join("\n")));
        }
        if self.syncing {
            ui.add(Spinner::new());
        }
    }

    fn show_widgets(&mut self, ui: &mut Ui) {
        let mut picked = None;
        let mut reset = false;
        let menu = MenuButton::new("Widgets").icon(Icon::Plus).menu_width(230.).show(ui, |ui| {
            let height = (ui.ctx.screen.height() - 120.).min(500.);
            ScrollArea::new().height(height).fade(16., 16.).show(ui, |ui| {
                reset = ui.add(MenuItem::new("Reset the board").icon(Icon::Grid)).clicked();
                ui.separator();
                for widget in Widget::ALL {
                    if ui.add(MenuItem::new(widget.title()).checked(self.board.has(widget))).clicked() {
                        picked = Some(widget);
                    }
                }
            });
        });
        if let Some(widget) = picked {
            self.board.toggle(widget);
        }
        if reset {
            self.board.reset();
            ui.ctx.set_popup(menu.id, false);
        }
        if picked.is_some() || reset {
            self.board.save();
        }
    }

    fn show_buttons(&mut self, ui: &mut Ui) {
        let customize =
            if self.editing { Button::new("Done").icon(Icon::Check).prominent() } else { Button::new("Customize").icon(Icon::Grid) };
        if ui.add(customize.id(Id::new("customize"))).clicked() {
            self.set_editing(!self.editing);
        }
        let dark = ui.ctx.theme.dark;
        let (icon, name) = if dark { (Icon::Sun, "Light theme") } else { (Icon::Moon, "Dark theme") };
        if ui.add(Button::icon_only(icon).id(Id::new("theme"))).on_hover_text(ui, name).clicked() {
            self.set_dark(!dark, ui.ctx);
            self.board.save();
        }
    }
}

/// A segmented control in a glass capsule, for places without glass of their own.
fn glass_segments(ui: &mut Ui, selected: &mut usize, labels: &[&str]) {
    let width = segments_width(ui, labels, 1.);
    let capsule = ui.allocate(vec2(width + 4., 38.));
    let id = ui.make_id("segments");
    let material = ui.ctx.theme.regular;
    let surface = ui.glass(id, capsule, Corner::Capsule, material, true);
    ui.in_rect("track", capsule.shrink(2.), |ui| {
        ui.surface = surface;
        ui.add(Segmented::new(selected, labels).fit().track_color(Color::TRANSPARENT).thumb_color(theme::thumb(surface)));
    });
}
