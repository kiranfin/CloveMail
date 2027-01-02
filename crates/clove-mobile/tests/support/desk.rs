//! A desk that only notes what it was asked to do.

use std::{
    cell::RefCell,
    path::{Path, PathBuf},
};

use clove_mobile::desk::{Desk, Kept};
use gpui_kit::{App, Task};

/// The other apps of a test.
#[derive(Default)]
pub struct Table {
    /// The names of the files that were opened or saved, and the texts that were shared.
    pub done: RefCell<Vec<String>>,
}

impl Table {
    fn note(&self, what: &str, of: &str) {
        self.done.borrow_mut().push(format!("{what} {of}"));
    }
}

fn name(file: &Path) -> String {
    file.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

impl Desk for Table {
    fn open(&self, file: &Path) -> bool {
        self.note("open", &name(file));
        true
    }

    fn save(&self, _: PathBuf, name: String, _: &App) -> Task<Kept> {
        self.note("save", &name);
        Task::ready(Kept::Saved)
    }

    fn share(&self, text: &str) {
        self.note("share", text);
    }
}
