//! Application start: log, fonts, theme and the main window.

use std::{
    fs, io,
    path::Path,
    sync::{Arc, Mutex},
};

use clove_core::{Appearance, Settings, Store, UiLanguage};
use gpui_kit::{
    App, AppContext as _, Bounds, KeyBinding, TitlebarOptions, WindowOptions, px, size,
};

use crate::{
    assets,
    data::{SETTINGS, data_folder, database_file, password_service},
    instance::{self, Start},
    services::{Live, Services},
    strings, theme,
    views::{
        CloseTab, FindInMail, ForgetSuggestion, Forward, MoveMails, NewMail, Reply, ReplyAll,
        SearchMails, SecondStart, SendMail, Shell, ShowRules, ShowSettings, ToggleSidebar,
    },
    window_place,
};

/// What Windows knows the app by, for its messages and the taskbar. The installer gives its
/// shortcuts the same one.
const APP_ID: &str = "kiranfin.CloveMail";
/// Window size on first start.
const DEFAULT_SIZE: (f32, f32) = (1440., 900.);
/// Smallest size the layout is designed for.
const MINIMUM_SIZE: (f32, f32) = (1100., 760.);
/// The window of a second start.
const NOTICE_SIZE: (f32, f32) = (480., 260.);
/// From this size on a log is put aside at the next start, so that it cannot fill the disk.
const LOG_LIMIT: u64 = 5 * 1024 * 1024;

/// Keeps one older log beside the new one. Another instance that is running goes on writing
/// into the file under its new name.
fn put_large_log_aside(folder: &Path) -> io::Result<()> {
    let log = folder.join("clove-mail.log");
    if !fs::metadata(&log).is_ok_and(|file| file.len() > LOG_LIMIT) {
        return Ok(());
    }
    fs::rename(&log, folder.join("clove-mail.old.log"))
}

/// Writes to `logs/clove-mail.log` in the data folder, or to the console if that fails.
fn start_log() {
    let folder = data_folder().join("logs");
    let mut kept = Ok(());
    let file = fs::create_dir_all(&folder).and_then(|()| {
        kept = put_large_log_aside(&folder);
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(folder.join("clove-mail.log"))
    });
    match file {
        Ok(file) => tracing_subscriber::fmt()
            // Never below info: libraries may write what mails hold at trace level.
            .with_max_level(tracing::Level::INFO)
            .with_ansi(false)
            .with_writer(Mutex::new(file))
            .init(),
        Err(error) => {
            tracing_subscriber::fmt()
                .with_max_level(tracing::Level::INFO)
                .with_writer(io::stderr)
                .init();
            tracing::warn!(%error, "no log file");
        }
    }
    // Only now there is somewhere to say it.
    if let Err(error) = kept {
        tracing::warn!(%error, "the large log stays");
    }
}

/// The language Windows speaks.
#[must_use]
pub fn system_language() -> UiLanguage {
    UiLanguage::of_locale(&sys_locale::get_locale().unwrap_or_default())
}

/// Runs the app until its main window is closed.
pub fn run() {
    start_log();
    // Kept until the app ends.
    let start = instance::claim(&database_file());
    let second = matches!(start, Start::Second);
    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(move |cx| {
            init(cx);
            if second {
                open_second_window(cx);
            } else {
                open_main_window(Store::new(data_folder()), cx);
            }
            cx.activate(true);
        });
    drop(start);
}

/// Says that Clove Mail runs already, and nothing else: nothing of the data is touched.
fn open_second_window(cx: &mut App) {
    strings::speak(system_language());
    let bounds = Bounds::centered(None, size(px(NOTICE_SIZE.0), px(NOTICE_SIZE.1)), cx);
    let options = WindowOptions {
        window_bounds: Some(gpui_kit::WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some(strings::APP_NAME.into()),
            ..TitlebarOptions::default()
        }),
        ..WindowOptions::default()
    };
    gpui_kit::open_window(options, cx, |_, cx| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.new(|_| SecondStart)
    })
    .detach();
}

/// Prepares the UI toolkit, the bundled fonts, the shortcuts and the default theme.
pub fn init(cx: &mut App) {
    // Before any window, and without it Windows shows no message.
    cx.set_app_identity(APP_ID, strings::APP_NAME);
    gpui_kit::init(cx);
    assets::load_fonts(cx);
    cx.bind_keys([
        KeyBinding::new("ctrl-b", ToggleSidebar, None),
        KeyBinding::new("ctrl-n", NewMail, None),
        KeyBinding::new("ctrl-r", Reply, None),
        KeyBinding::new("ctrl-shift-r", ReplyAll, None),
        KeyBinding::new("ctrl-shift-f", Forward, None),
        KeyBinding::new("ctrl-shift-v", MoveMails, None),
        KeyBinding::new("ctrl-shift-e", ShowRules, None),
        KeyBinding::new("ctrl-w", CloseTab, None),
        KeyBinding::new("ctrl-,", ShowSettings, None),
        KeyBinding::new("ctrl-k", SearchMails, None),
        KeyBinding::new("ctrl-f", FindInMail, None),
        // Ahead of what the fields would make of them.
        KeyBinding::new("ctrl-k", SearchMails, Some("Input")),
        KeyBinding::new("ctrl-f", FindInMail, Some("Input")),
        KeyBinding::new("ctrl-enter", SendMail, None),
        // Ahead of the line break the fields of a mail would make of it.
        KeyBinding::new("ctrl-enter", SendMail, Some("Composer > Input")),
        // Ahead of "cut" in the field, which gets the keys while nothing is offered.
        KeyBinding::new("shift-delete", ForgetSuggestion, Some("Recipients > Input")),
    ]);
    theme::apply(Appearance::default(), cx);
}

fn open_main_window(store: Store, cx: &mut App) {
    // A file that cannot be read is reported by the shell, which reads it again.
    let saved = store.load::<Settings>(SETTINGS).ok().and_then(|s| s.window);
    let fallback = Bounds::centered(None, size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1)), cx);
    let screens: Vec<_> = cx
        .displays()
        .iter()
        .map(|screen| (screen.id(), screen.bounds()))
        .collect();
    let (display_id, bounds) = window_place::opening(saved, &screens, fallback);
    let options = WindowOptions {
        window_bounds: Some(bounds),
        display_id,
        window_min_size: Some(size(px(MINIMUM_SIZE.0), px(MINIMUM_SIZE.1))),
        titlebar: Some(TitlebarOptions {
            title: Some(strings::APP_NAME.into()),
            // The app draws its own title bar.
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..WindowOptions::default()
    };
    gpui_kit::open_window(options, cx, |window, cx| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let database = database_file();
        // Before anything has the file open.
        if let Err(error) = clove_store::rebuild_if_asked(&database) {
            tracing::warn!(%error, "the database was not made anew");
        }
        let services = Services {
            servers: Arc::new(Live::new(password_service(), database.clone())),
            database,
        };
        cx.new(|cx| Shell::new(store, services, system_language(), window, cx))
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_log_is_put_aside_and_replaces_the_one_before() {
        let folder = std::env::temp_dir().join(format!("clove-log-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let (log, old) = (
            folder.join("clove-mail.log"),
            folder.join("clove-mail.old.log"),
        );

        fs::write(&log, "small").unwrap();
        put_large_log_aside(&folder).unwrap();
        assert!(log.exists() && !old.exists());

        fs::write(&old, "from before").unwrap();
        fs::File::create(&log)
            .unwrap()
            .set_len(LOG_LIMIT + 1)
            .unwrap();
        put_large_log_aside(&folder).unwrap();
        assert!(!log.exists());
        assert_eq!(fs::metadata(&old).unwrap().len(), LOG_LIMIT + 1);

        fs::remove_dir_all(&folder).unwrap();
    }
}
