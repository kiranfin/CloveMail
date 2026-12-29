//! The app on a data folder of its own, so that no real data appears or changes.

use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use clove_app::{app, views::Shell};
use clove_core::{Settings, Store, UiLanguage};
use gpui_kit::{
    AppContext as _, ElementId, Entity, TestAppContext, VisualTestContext, base::Root,
    test::TestWindowExt as _,
};

/// A folder below the system temp folder, removed when dropped, and what Windows speaks.
pub struct World {
    folder: PathBuf,
    /// German, so that the tests do not depend on the PC.
    pub windows_speaks: UiLanguage,
}

impl World {
    pub fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("clove-ui-{}-{number}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Self {
            folder,
            windows_speaks: UiLanguage::German,
        }
    }

    /// Writes the settings file as it is.
    pub fn seed_settings(&self, content: &str) {
        fs::write(self.folder.join("settings.json"), content).unwrap();
    }

    pub fn settings_file(&self) -> String {
        fs::read_to_string(self.folder.join("settings.json")).unwrap_or_default()
    }

    pub fn saved_settings(&self) -> Settings {
        Store::new(self.folder.clone())
            .load("settings.json")
            .unwrap()
    }

    /// Starts the app on this folder, as a fresh process would.
    pub fn start<'a>(&self, cx: &'a mut TestAppContext) -> App<'a> {
        let store = Store::new(self.folder.clone());
        let system = self.windows_speaks;
        cx.update(app::init);
        let mut shell = None;
        // Inside the same root as the real window, which is what keeps Tab in a dialog.
        let (_, cx) = cx.add_window_view(|window, cx| {
            let view = cx.new(|cx| Shell::new(store, system, window, cx));
            shell = Some(view.clone());
            Root::new(view, window, cx)
        });
        let mut app = App {
            cx,
            shell: shell.unwrap(),
        };
        app.settle();
        app
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// The running app.
pub struct App<'a> {
    pub cx: &'a mut VisualTestContext,
    shell: Entity<Shell>,
}

impl App<'_> {
    pub fn settle(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    pub fn settings(&mut self) -> Settings {
        let shell = self.shell.clone();
        self.cx.update(|_, cx| shell.read(cx).settings().clone())
    }

    pub fn click(&mut self, id: impl Into<ElementId>) {
        self.cx.update(|window, cx| window.click(id, cx));
        self.settle();
    }

    pub fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.settle();
    }

    /// How wide the element is drawn.
    pub fn width(&mut self, id: impl Into<ElementId>) -> f32 {
        self.cx
            .update(|window, _| window.find(id).bounds().size.width.into())
    }

    pub fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    /// What a screen reader calls the element.
    pub fn label(&mut self, id: impl Into<ElementId>) -> String {
        self.cx.update(|window, _| {
            let found = window.find(id);
            found.label().unwrap_or_default().to_owned()
        })
    }
}
