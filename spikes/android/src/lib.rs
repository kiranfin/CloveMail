//! Clove Mail's components on Android, to judge scrolling, touch and the keyboard.
#![allow(dead_code, unused_imports)]

mod assets;
mod chrome;
mod components;
mod mails;
mod rows;
mod screen;
mod strings;
mod trial;
#[path = "../../../crates/clove-app/src/theme/mod.rs"]
mod theme;

// Links the JNI symbols the Java activity calls.
extern crate gpui_mobile;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use gpui::{AppContext as _, Application, WindowOptions};
    use gpui_mobile::android::jni;

    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("clove-spike"),
    );
    jni::install_panic_hook();
    gpui_mobile::android::trial::read_property();
    let _platform = jni::init_platform(&app);
    let Some(shared) = jni::shared_platform() else {
        log::error!("no platform");
        return;
    };
    Application::with_platform(shared.into_rc())
        .with_assets(assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            assets::load_fonts(cx);
            theme::apply(clove_core::Appearance::default(), cx);
            let opened = cx.open_window(WindowOptions::default(), |window, cx| {
                let screen = cx.new(|cx| screen::Screen::new(window, cx));
                cx.new(|cx| gpui_kit::component::Root::new(screen, window, cx))
            });
            if let Err(error) = opened {
                log::error!("window failed to open: {error:#}");
            }
        });
}
