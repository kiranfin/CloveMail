//! A mailbox with invented mails in a folder of its own and servers that reach nowhere, for
//! the tests and for the window on the PC. Nothing in it is from a person.
// The tests and the example each use their own part of it.
#![allow(dead_code, clippy::expect_used)]

mod desk;
mod mails;
mod servers;

use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

pub use desk::Table;
pub use mails::seed;
pub use servers::Fake;

/// A folder of its own below the temporary one, removed when dropped.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("clove-phone-{}-{number}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a scratch folder");
        Self(folder)
    }

    pub fn database(&self) -> PathBuf {
        database(&self.0)
    }
}

/// The database in a folder of the app.
pub fn database(folder: &Path) -> PathBuf {
    folder.join("mail.db")
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
