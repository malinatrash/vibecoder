//! The sky behind the glass: layered waves in shades of one blue, drawn once per theme.

use std::f32::consts::TAU;

use rust_glass::prelude::*;

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1200;

struct Palette {
    top: u32,
    bottom: u32,
    /// From the farthest wave to the nearest one: its crest and its body.
    waves: [(u32, u32); 5],
}

const DARK: Palette = Palette {
    top: 0x0D3352,
    bottom: 0x10466E,
    waves: [(0x1E78AF, 0x0E4B73), (0x1C8AC9, 0x0B5581), (0x2AA5E6, 0x0A6A9F), (0x4FBDF3, 0x0B7FBF), (0x86D7FB, 0x159ADB)],
};

const LIGHT: Palette = Palette {
    top: 0xF2FAFF,
    bottom: 0xD3EDFC,
    waves: [(0xFFFFFF, 0xCBEAFC), (0xF4FBFF, 0xADDFFB), (0xE0F4FE, 0x8AD2F9), (0xC4EAFD, 0x62C3F6), (0xA5DFFC, 0x38B1F0)],
};

/// Where a wave runs: height, slope, two swells with their frequency and phase.
const SHAPES: [[f32; 7]; 5] = [
    [0.24, -0.10, 0.075, 0.62, 0.08, 0.018, 1.9],
    [0.42, 0.10, 0.085, 0.70, 0.46, 0.020, 1.7],
    [0.60, -0.08, 0.080, 0.78, 0.86, 0.016, 2.1],
    [0.77, 0.09, 0.065, 0.85, 0.30, 0.015, 1.8],
    [0.93, -0.07, 0.055, 0.92, 0.72, 0.012, 2.3],
];

#[derive(Default)]
pub struct Wallpaper {
    images: [Option<ImageId>; 2],
}

impl Wallpaper {
    pub fn show(&mut self, ctx: &mut Context) {
        let dark = ctx.theme.dark;
        let image =
            *self.images[dark as usize].get_or_insert_with(|| ctx.add_image(WIDTH, HEIGHT, paint(if dark { &DARK } else { &LIGHT })));
        // The glass at the border bends what lies past it, so the sky goes on there.
        let area = ctx.screen.expand(64.0);
        let ratio = area.width() / area.height() / (WIDTH as f32 / HEIGHT as f32);
        let seen = vec2(ratio.min(1.0), (1.0 / ratio).min(1.0));
        ctx.background().image(area, 0.0, image, Rect::from_center_size(vec2(0.5, 0.5), seen), Color::WHITE);
    }
}

fn paint(palette: &Palette) -> Vec<u8> {
    let color = |hex: u32| [(hex >> 16) as f32, (hex >> 8 & 0xFF) as f32, (hex & 0xFF) as f32].map(|part| part % 256.0);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|part| a[part] + (b[part] - a[part]) * t);
    let crests: Vec<[f32; 5]> = (0..WIDTH).map(|x| SHAPES.map(|shape| crest(shape, x as f32 / WIDTH as f32))).collect();
    let waves = palette.waves.map(|(crest, body)| (color(crest), color(body)));
    let (top, bottom) = (color(palette.top), color(palette.bottom));
    let mut pixels = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
    for y in 0..HEIGHT {
        let height = y as f32 / HEIGHT as f32;
        for x in 0..WIDTH {
            let mut pixel = mix(top, bottom, height);
            for (line, (crest, body)) in crests[x as usize].iter().zip(waves) {
                let depth = height - line;
                let inside = (depth * HEIGHT as f32 + 0.5).clamp(0.0, 1.0);
                if inside > 0.0 {
                    pixel = mix(pixel, mix(crest, body, (depth / 0.22).clamp(0.0, 1.0).sqrt()), inside);
                }
            }
            // A little noise hides the steps of 8 bit color in the slow gradients.
            let noise = (x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77)).wrapping_mul(0xC2B2_AE3D) >> 24;
            let noise = noise as f32 / 255.0 - 0.5;
            pixels.extend(pixel.map(|part| (part + noise + 0.5) as u8));
            pixels.push(255);
        }
    }
    pixels
}

fn crest([height, slope, swell, frequency, phase, ripple, faster]: [f32; 7], x: f32) -> f32 {
    height + slope * (x - 0.5) + swell * (TAU * (x * frequency + phase)).sin() + ripple * (TAU * (x * faster + phase * 2.0)).sin()
}
