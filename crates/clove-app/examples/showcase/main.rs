//! Every component in every state, in a window of the PC.
//! `cargo run -p clove-app --example showcase`

use clove_app::{
    app, assets,
    data::{SETTINGS, data_folder},
};
use clove_core::{Settings, Store};
use clove_ui::showcase::Showcase;
use gpui_kit::{AppContext as _, TitlebarOptions, WindowOptions};

fn main() {
    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(|cx| {
            app::init(cx);
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Clove Mail Showcase".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..WindowOptions::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.on_window_closed(|cx, _| cx.quit()).detach();
                let store = Store::new(data_folder());
                let settings: Settings = store.load(SETTINGS).unwrap_or_default();
                cx.new(|cx| Showcase::new(settings, app::system_language(), window, cx))
            })
            .detach();
            cx.activate(true);
        });
}
