use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::*;

/// GPUI Kit's own theme with sky blue in place of its neutral accents.
pub fn apply(dark: bool, cx: &mut App) {
    Theme::change(if dark { ThemeMode::Dark } else { ThemeMode::Light }, None, cx);
    Theme::update(cx, |theme| {
        let color = |hex: u32| Hsla::from(rgb(hex));
        let (sky, hover, active) = if dark { (0x38bdf8, 0x7dd3fc, 0x0ea5e9) } else { (0x38bdf8, 0x0ea5e9, 0x0284c7) };
        let (page, card, line, ink, quiet, soft) = if dark {
            (0x0b141c, 0x111d28, 0x1e2f3e, 0xe6f1f8, 0x8aa3b5, 0x182835)
        } else {
            (0xf3f9fd, 0xffffff, 0xd8e8f2, 0x0c2233, 0x567084, 0xe6f3fb)
        };
        let colors = &mut theme.colors;
        colors.background = color(page);
        colors.foreground = color(ink);
        colors.title_bar = color(page);
        colors.title_bar_border = color(line);
        colors.group_box = color(card);
        colors.group_box_foreground = color(ink);
        colors.popover = color(card);
        colors.popover_foreground = color(ink);
        colors.border = color(line);
        colors.input = color(line);
        colors.muted = color(soft);
        colors.muted_foreground = color(quiet);
        colors.accent = color(soft);
        colors.accent_foreground = color(ink);
        colors.secondary = color(soft);
        colors.secondary_foreground = color(ink);
        colors.primary = color(sky);
        colors.primary_hover = color(hover);
        colors.primary_active = color(active);
        colors.primary_foreground = color(0x082f49);
        colors.button_primary = color(sky);
        colors.button_primary_hover = color(hover);
        colors.button_primary_active = color(active);
        colors.button_primary_foreground = color(0x082f49);
        colors.progress_bar = color(if dark { 0x38bdf8 } else { 0x0ea5e9 });
        colors.chart_1 = color(if dark { 0x38bdf8 } else { 0x0ea5e9 });
        colors.chart_grid = color(line);
        colors.ring = color(sky);
        colors.selection = color(sky).opacity(0.3);
    });
}

/// The calendar's ramp: an empty cell, then four steps away from the surface.
pub fn heat(level: usize, cx: &App) -> Hsla {
    let ramp = if cx.theme().is_dark() {
        [0x182835, 0x0c4a6e, 0x0369a1, 0x0ea5e9, 0x7dd3fc]
    } else {
        [0xe8f1f7, 0xbae6fd, 0x7dd3fc, 0x0ea5e9, 0x0369a1]
    };
    rgb(ramp[level.min(4)]).into()
}
