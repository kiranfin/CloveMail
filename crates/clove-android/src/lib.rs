//! The entry point Android calls. Everything the app shows lives in `clove-mobile`.
#![cfg(target_os = "android")]

mod desk;
mod system;

use std::{rc::Rc, sync::Arc};

use android_activity::AndroidApp;
use clove_flow::servers::Live;
use clove_mobile::{Device, saved::Store};
use gpui::{Application, WindowOptions};
use gpui_mobile::android::jni;

/// `android-activity` looks for this name when it has loaded the library.
// Exporting a name is all that is unsafe here: no other symbol of the program is called so.
// The ABI and the argument by value are what `android-activity` declares and calls.
#[allow(
    unsafe_code,
    clippy::no_mangle_with_rust_abi,
    clippy::needless_pass_by_value
)]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("clove")
            // Only our own crates: libraries may write addresses or answers of servers.
            .with_filter(
                android_logger::FilterBuilder::new()
                    .parse("off,clove=info")
                    .build(),
            ),
    );
    jni::install_panic_hook();
    // Kept until the app ends.
    let _platform = jni::init_platform(&app);
    let Some(platform) = jni::shared_platform() else {
        log::error!("no platform to run on");
        return;
    };
    // The private folder of the app, which no backup takes along.
    let Some(folder) = app.internal_data_path() else {
        log::error!("no folder for the data of the app");
        return;
    };
    // Without these the app runs, and says at every address what does not work.
    if let Err(error) = system::trust_as_android_does() {
        log::error!("certificates cannot be checked: {error}");
    }
    if clove_sync::use_android_keystore().is_err() {
        log::error!("passwords cannot be kept");
    }
    let database = folder.join("mail.db");
    let device = Device {
        store: Store::in_folder(&folder),
        servers: Arc::new(Live::new("CloveMail", database.clone())),
        desk: Rc::new(desk::Apps),
        database,
        text_scale: system::text_scale(),
        on_look: system::icons_for,
        bars: (gpui_kit::px(0.), gpui_kit::px(0.)),
    };
    Application::with_platform(platform.into_rc())
        .with_assets(clove_ui::assets::Assets)
        .run(move |cx| {
            clove_mobile::init(cx);
            let opened = gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                clove_mobile::first_view(device, window, cx)
            });
            opened.detach();
            cx.activate(true);
        });
}
