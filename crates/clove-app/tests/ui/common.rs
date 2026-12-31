//! The app on a data folder of its own, so that no real data appears or changes.

use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use clove_app::{app, comfort::Comfort, services::Services, views::Shell};
use clove_core::{
    Settings, Store, UiLanguage,
    mail::{Account, AccountId},
};
use clove_store::MailStore;
use clove_sync::SyncState;
use gpui_kit::{
    AppContext as _, ElementId, Entity, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, TestAppContext, VisualTestContext, base::Root, test::TestWindowExt as _,
};

use crate::{releases::FakeReleases, servers::FakeServers};

/// A folder below the system temp folder, removed when dropped, and what Windows speaks.
pub struct World {
    folder: PathBuf,
    /// German, so that the tests do not depend on the PC.
    pub windows_speaks: UiLanguage,
    /// What Windows is set to, the same on every PC.
    pub comfort: Arc<Mutex<Comfort>>,
    /// Outlives a restart of the app, as the real servers do.
    pub servers: Arc<FakeServers>,
    pub releases: Arc<FakeReleases>,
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
            comfort: Arc::default(),
            servers: Arc::default(),
            releases: Arc::default(),
        }
    }

    /// The file of the mail database.
    pub fn database_file(&self) -> PathBuf {
        self.folder.join("mail.db")
    }

    /// The database as the sync would open it.
    pub fn mail_store(&self) -> MailStore {
        MailStore::open(&self.database_file()).unwrap()
    }

    /// A file outside the data folder of the app, to attach.
    pub fn file(&self, name: &str, content: &[u8]) -> PathBuf {
        let folder = self.folder.join("elsewhere");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(name), content).unwrap();
        folder.join(name)
    }

    /// The folder of the opened files of mails.
    pub fn opened(&self) -> PathBuf {
        self.folder.join("opened")
    }

    /// How many copies of files the drafts have.
    pub fn draft_files(&self) -> usize {
        fs::read_dir(self.folder.join("draft-files")).map_or(0, Iterator::count)
    }

    /// The folder of the files for the browser.
    pub fn originals(&self) -> PathBuf {
        self.folder.join("originals")
    }

    /// Writes the database file as it is.
    pub fn seed_database(&self, content: &str) {
        fs::write(self.folder.join("mail.db"), content).unwrap();
    }

    pub fn database(&self) -> String {
        fs::read_to_string(self.folder.join("mail.db")).unwrap_or_default()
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
        let comfort = self.comfort.clone();
        let services = Services {
            ask_windows: Arc::new(move || *comfort.lock().unwrap()),
            database: self.folder.join("mail.db"),
            servers: self.servers.clone(),
            updates: self.releases.services(),
        };
        cx.update(app::init);
        let mut shell = None;
        // Inside the same root as the real window, which is what keeps Tab in a dialog.
        let (_, cx) = cx.add_window_view(|window, cx| {
            let view = cx.new(|cx| Shell::new(store, services, system, window, cx));
            shell = Some(view.clone());
            Root::new(view, window, cx)
        });
        // A screen reader listens in every test. GPUI then stops at two nodes with one id, and
        // every state on the way is checked for names.
        cx.simulate_accessibility_activation();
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

fn is_unnamed(node: &serde_json::Value) -> bool {
    let told = &node["aria"];
    let used = told["on_action"].as_array().is_some_and(|actions| {
        actions
            .iter()
            .any(|action| action == "Click" || action == "Focus")
    });
    let kind = ["Dialog", "Image", "TabList", "Tree"];
    let said = ["label", "value"].iter().any(|key| {
        told[key]
            .as_str()
            .is_some_and(|text| !text.trim().is_empty())
    });
    let of_kind = kind.iter().any(|kind| told["role"] == *kind);
    // The window itself is named by its title, a menu and the list of a choice need none of their own in Windows.
    let exempt = ["Window", "Menu", "List"]
        .iter()
        .any(|kind| told["role"] == *kind);
    !exempt && !said && (used || of_kind)
}

/// The running app.
pub struct App<'a> {
    pub cx: &'a mut VisualTestContext,
    shell: Entity<Shell>,
}

impl App<'_> {
    pub fn settle(&mut self) {
        self.cx.run_until_parked();
        // Past the pause between two reads of the inbox.
        self.cx.executor().advance_clock(Duration::from_secs(1));
        self.cx.run_until_parked();
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
        let unnamed = self.unnamed();
        assert!(unnamed.is_empty(), "controls without a name: {unnamed:#?}");
    }

    /// What a screen reader is told of the window.
    pub fn tree(&mut self) -> String {
        let tree = self.cx.update(|window, _| window.debug_a11y_tree_json());
        tree.unwrap_or_default()
    }

    /// What can be used or focused and has nothing a screen reader could call it.
    fn unnamed(&mut self) -> Vec<String> {
        let tree = self.cx.update(|window, _| window.debug_a11y_tree_json());
        let Some(tree) = tree else {
            return Vec::new();
        };
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        let nodes = tree["nodes"].as_object().unwrap().values();
        nodes
            .filter(|node| is_unnamed(node))
            .map(ToString::to_string)
            .collect()
    }

    pub fn settings(&mut self) -> Settings {
        let shell = self.shell.clone();
        self.cx.update(|_, cx| shell.read(cx).settings().clone())
    }

    pub fn click(&mut self, id: impl Into<ElementId>) {
        self.cx.update(|window, cx| window.click(id, cx));
        self.settle();
    }

    /// Opens the settings of an address by its menu.
    pub fn edit(&mut self, account: u64) {
        let entry = ("address", account);
        let middle = self
            .cx
            .update(|window, _| window.find(entry).bounds().center());
        self.cx
            .simulate_mouse_down(middle, MouseButton::Right, Modifiers::none());
        self.settle();
        self.press("down");
        self.press("enter");
    }

    /// What the window knows about the sync of an account.
    pub fn state(&mut self, account: i64) -> Option<SyncState> {
        let shell = self.shell.clone();
        self.cx
            .update(|_, cx| shell.read(cx).book().state(AccountId(account)))
    }

    pub fn accounts(&mut self) -> Vec<Account> {
        let shell = self.shell.clone();
        self.cx
            .update(|_, cx| shell.read(cx).book().accounts().to_vec())
    }

    /// Clicks into a field and types at the end of what is there.
    pub fn type_into(&mut self, id: &'static str, text: &str) {
        self.click(id);
        self.press("end");
        self.cx.simulate_input(text);
        self.settle();
    }

    /// Types over all of what is in a field.
    pub fn replace(&mut self, id: &'static str, text: &str) {
        self.click(id);
        self.press("ctrl-a");
        self.cx.simulate_input(text);
        self.settle();
    }

    pub fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.settle();
    }

    /// Presses the button that has the keyboard. It is pressed when the key comes up again,
    /// which `press` leaves out.
    pub fn push_button(&mut self) {
        let keystroke = Keystroke::parse("enter").unwrap();
        self.cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        self.cx.simulate_event(KeyUpEvent { keystroke });
        self.settle();
    }

    /// How wide the element is drawn.
    pub fn width(&mut self, id: impl Into<ElementId>) -> f32 {
        self.cx
            .update(|window, _| window.find(id).bounds().size.width.into())
    }

    /// How high the element is drawn.
    pub fn height(&mut self, id: impl Into<ElementId>) -> f32 {
        self.cx
            .update(|window, _| window.find(id).bounds().size.height.into())
    }

    /// Where the upper edge of the element is.
    pub fn top(&mut self, id: impl Into<ElementId>) -> f32 {
        self.cx
            .update(|window, _| window.find(id).bounds().origin.y.into())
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
