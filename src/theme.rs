//! Sky blue glass: colors, materials and fonts.

use lucide_icons::LUCIDE_FONT_BYTES;
use rust_glass::prelude::*;

/// Cards let the wallpaper through but stay calm enough to read numbers on.
const CARD: Material = Material {
    refraction: 30.0,
    depth: 22.0,
    blur: 9.0,
    light_range: (0.66, 1.0),
    dark_range: (0.09, 0.46),
    saturation: 1.7,
    shadow: 0.16,
    shadow_radius: 20.0,
    shadow_y: 7.0,
    light_spill: 0.2,
    ..Material::THICK
};

pub const CARD_CORNER: f32 = 24.0;

/// Loads the icons. They take the place of the monospace font, which nothing here uses.
pub fn install(ctx: &mut Context) {
    ctx.text.add_font(LUCIDE_FONT_BYTES.to_vec());
    ctx.text.mono = "lucide".into();
}

pub fn apply(dark: bool, ctx: &mut Context) {
    ctx.theme.dark = dark;
    ctx.theme.accent = if dark { Color::hex(0x0EA5E9) } else { Color::hex(0x0284C7) };
    ctx.theme.spacing = 8.0;
}

pub fn card() -> Material {
    CARD
}

/// Sky blue as ink and as fill, bright enough for the surface it sits on.
pub fn sky(surface: Surface) -> Color {
    Color::hex(0x0284C7).lerp(Color::hex(0x38BDF8), surface.darkness())
}

/// What reads well on a filled sky blue shape.
pub fn on_sky(surface: Surface) -> Color {
    Color::WHITE.lerp(Color::hex(0x082F49), surface.darkness())
}

/// The selected part of a segmented control.
pub fn thumb(surface: Surface) -> Color {
    Color::WHITE.lerp(Color::hex(0x0B78B5), surface.darkness())
}

/// The calendar's ramp. An empty cell is a well in the glass, so every busy one stands out from it.
pub fn heat(level: usize, surface: Surface) -> Color {
    let (light, dark) = match level {
        0 => (Color::hex(0x0C4A6E).alpha(0.09), Color::black(0.30)),
        1 => (Color::hex(0xBAE6FD), Color::hex(0x0B5C8C)),
        2 => (Color::hex(0x7DD3FC), Color::hex(0x0284C7)),
        3 => (Color::hex(0x0EA5E9), Color::hex(0x38BDF8)),
        _ => (Color::hex(0x0369A1), Color::hex(0xBAE6FD)),
    };
    light.lerp(dark, surface.darkness())
}
