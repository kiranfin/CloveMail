//! The app of the phone in a window of the PC, at the size that was designed for, with an
//! invented mailbox and servers that reach nowhere. For screenshots:
//! `cargo run -p clove-mobile --features driver --example phone`.

#[path = "../tests/support/mod.rs"]
mod support;

use clove_mobile::{Device, saved::Store};
use gpui_kit::{Bounds, WindowBounds, WindowOptions, px, size};
use jiff::Timestamp;

fn main() {
    // With a folder named, what is in it stays; an empty one gets the invented mails.
    let scratch = support::Scratch::new();
    let named = std::env::var_os("CLOVE_DATA_DIR").map(std::path::PathBuf::from);
    let folder = named.unwrap_or_else(|| scratch.0.clone());
    let database = support::database(&folder);
    if !database.exists() {
        support::seed(&database, Timestamp::now().as_second());
    }
    gpui_kit::platform::application()
        .with_assets(clove_ui::assets::Assets)
        .run(move |cx| {
            clove_mobile::init(cx);
            let device = Device {
                store: Store::in_folder(&folder),
                servers: support::Fake::new(database.clone()),
                desk: std::rc::Rc::new(support::Table::default()),
                database,
                text_scale: 1.0,
                // The room the design leaves for the bars of Android.
                bars: (px(32.), px(24.)),
                on_look: |_| {},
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
    drop(scratch);
}
