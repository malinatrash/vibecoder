//! PNG in and out.

use std::fs::File;
use std::io::{BufWriter, Cursor};

use anyhow::Result;
use rust_glass::app::WindowIcon;

/// The icon of the window and the task bar. macOS takes it from the app bundle instead.
pub fn window_icon() -> Option<WindowIcon> {
    let mut reader = png::Decoder::new(Cursor::new(include_bytes!("../assets/icon.png"))).read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut rgba).ok()?;
    Some(WindowIcon { width: frame.width, height: frame.height, rgba })
}

pub fn save(path: &str, width: u32, height: u32, rgba: &[u8]) -> Result<()> {
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(rgba)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_window_icon_is_a_square_of_rgba() {
        let icon = super::window_icon().unwrap();
        assert_eq!((icon.width, icon.rgba.len()), (icon.height, (icon.width * icon.height * 4) as usize));
    }
}
