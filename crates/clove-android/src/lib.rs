//! The entry point Android calls. Everything the app shows lives in `clove-mobile`.
#![cfg(target_os = "android")]

mod system;

use android_activity::AndroidApp;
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
            .with_tag("clove"),
    );
    jni::install_panic_hook();
    // Kept until the app ends.
    let _platform = jni::init_platform(&app);
    let Some(platform) = jni::shared_platform() else {
        log::error!("no platform to run on");
        return;
    };
    let device = Device {
        store: app
            .internal_data_path()
            .map(|folder| Store::in_folder(&folder))
            .unwrap_or_default(),
        text_scale: system::text_scale(),
        on_look: system::icons_for,
        ..Device::default()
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
