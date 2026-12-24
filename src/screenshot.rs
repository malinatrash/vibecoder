//! `--screenshot out.png [--light] [--customize] [--size 1280x860]`

use std::time::Duration;

use gpui_kit::component::TitleBar;
use gpui_kit::*;

use crate::app::{Dashboard, Space};
use crate::theme;

pub fn run(space: Space) {
    let arguments: Vec<String> = std::env::args().collect();
    let value = |flag: &str| arguments.iter().position(|argument| argument == flag).and_then(|index| arguments.get(index + 1)).cloned();
    let path = value("--screenshot").expect("--screenshot needs a path");
    let (width, height) = value("--size")
        .and_then(|size| size.split_once('x').and_then(|(width, height)| Some((width.parse().ok()?, height.parse().ok()?))))
        .unwrap_or((1280., 860.));
    let light = arguments.iter().any(|argument| argument == "--light");
    let customize = arguments.iter().any(|argument| argument == "--customize");
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(-10_000.), px(-10_000.)), size(px(width), px(height))))),
            show: false,
            focus: false,
            ..TitleBar::window_options()
        };
        let (window, dashboard) =
            gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| Dashboard::new(space, window, cx))).expect("window failed to open");
        theme::apply(!light, cx);
        dashboard.update(cx, |dashboard, cx| dashboard.set_editing(customize, cx));
        cx.spawn(async move |cx| {
            // Loading takes a moment, and so does the grid settling into place.
            for _ in 0..12 {
                cx.background_executor().timer(Duration::from_millis(250)).await;
                window.update(cx, |_, window, cx| window.draw(cx).clear(cx)).ok();
            }
            let image = window.update(cx, |_, window, _| window.render_to_image());
            match image {
                Ok(Ok(image)) => image.save(&path).expect("cannot write the image"),
                Ok(Err(error)) | Err(error) => eprintln!("{error:#}"),
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}
