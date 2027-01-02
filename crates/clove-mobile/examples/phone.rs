//! The app of the phone in a window of the PC, at the size that was designed for. For
//! screenshots: `cargo run -p clove-mobile --features driver --example phone`.

use clove_mobile::{Device, saved::Store};
use gpui_kit::{Bounds, WindowBounds, WindowOptions, px, size};

fn main() {
    gpui_kit::platform::application()
        .with_assets(clove_ui::assets::Assets)
        .run(|cx| {
            clove_mobile::init(cx);
            let device = Device {
                store: std::env::var_os("CLOVE_DATA_DIR")
                    .map_or_else(Store::default, |folder| Store::in_folder(folder.as_ref())),
                // The room the design leaves for the bars of Android.
                bars: (px(32.), px(24.)),
                ..Device::default()
            };
            let bounds = Bounds::centered(None, size(px(360.), px(780.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..WindowOptions::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                clove_mobile::first_view(device, window, cx)
            })
            .detach();
            cx.activate(true);
        });
}
