//! The window frame. On macOS the glass reaches the top edge and shares it with the traffic lights.

#[cfg(target_os = "macos")]
pub use macos::Frame;
#[cfg(not(target_os = "macos"))]
pub use system::Frame;

#[cfg(target_os = "macos")]
mod macos {
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSToolbar, NSView, NSWindow, NSWindowStyleMask, NSWindowTitleVisibility, NSWindowToolbarStyle};
    use rust_glass::winit::raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    use rust_glass::winit::window::Window;

    #[derive(Default)]
    pub struct Frame {
        window: Option<Retained<NSWindow>>,
    }

    impl Frame {
        pub fn new(window: &Window) -> Self {
            let Ok(RawWindowHandle::AppKit(handle)) = window.window_handle().map(|handle| handle.as_raw()) else { return Self::default() };
            // SAFETY: winit hands out its live content view, and calls this on the main thread.
            let window = unsafe { handle.ns_view.cast::<NSView>().as_ref() }.window();
            if let (Some(window), Some(thread)) = (&window, MainThreadMarker::new()) {
                window.setTitlebarAppearsTransparent(true);
                window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
                window.setStyleMask(window.styleMask() | NSWindowStyleMask::FullSizeContentView);
                // An empty toolbar makes the title bar tall enough to center the lights on ours.
                window.setToolbar(Some(&NSToolbar::new(thread)));
                window.setToolbarStyle(NSWindowToolbarStyle::Unified);
            }
            Self { window }
        }

        /// Room the traffic lights take at the left of the toolbar.
        pub fn lights(&self) -> f32 {
            let covered = self.window.as_ref().is_some_and(|window| !window.styleMask().contains(NSWindowStyleMask::FullScreen));
            if covered { 78. } else { 0. }
        }

        /// Lets the next press move the window, as an empty part of a title bar does.
        pub fn set_draggable(&self, draggable: bool) {
            if let Some(window) = &self.window
                && window.isMovableByWindowBackground() != draggable
            {
                window.setMovableByWindowBackground(draggable);
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod system {
    use rust_glass::winit::window::Window;

    #[derive(Default)]
    pub struct Frame {}

    impl Frame {
        pub fn new(_: &Window) -> Self {
            Self {}
        }

        pub fn lights(&self) -> f32 {
            0.
        }

        pub fn set_draggable(&self, _: bool) {}
    }
}
