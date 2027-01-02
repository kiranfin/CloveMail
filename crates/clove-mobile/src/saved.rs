//! What the app remembers while Android has ended it: where the user was and the look.

use std::path::{Path, PathBuf};

use clove_core::ColorScheme;
use serde::{Deserialize, Serialize};

use crate::nav::Nav;

const FILE: &str = "phone.json";

/// Everything that survives the app.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    /// Where the user was.
    pub nav: Nav,
    /// The chosen color scheme.
    pub scheme: ColorScheme,
}

/// Where it is kept, if the app has a folder of its own.
#[derive(Debug, Clone, Default)]
pub struct Store(Option<PathBuf>);

impl Store {
    /// Keeps it in `folder`, the private folder of the app.
    #[must_use]
    pub fn in_folder(folder: &Path) -> Self {
        Self(Some(folder.join(FILE)))
    }

    /// What was kept. Nothing or something unreadable gives a fresh start.
    #[must_use]
    pub fn load(&self) -> Saved {
        let Some(path) = &self.0 else {
            return Saved::default();
        };
        let read = match std::fs::read(path) {
            Ok(read) => read,
            Err(error) => {
                if error.kind() != std::io::ErrorKind::NotFound {
                    tracing::warn!(%error, "the state of the app could not be read");
                }
                return Saved::default();
            }
        };
        let saved = serde_json::from_slice::<Saved>(&read).unwrap_or_else(|error| {
            tracing::warn!(%error, "the state of the app is damaged");
            Saved::default()
        });
        Saved {
            nav: saved.nav.repaired(),
            ..saved
        }
    }

    /// Writes it down. The file is replaced in one step, so that it is never half written.
    pub fn save(&self, saved: &Saved) {
        let Some(path) = &self.0 else { return };
        let beside = path.with_extension("new");
        let written = serde_json::to_vec(saved)
            .map_err(std::io::Error::from)
            .and_then(|bytes| std::fs::write(&beside, bytes))
            .and_then(|()| std::fs::rename(&beside, path));
        if let Err(error) = written {
            tracing::warn!(%error, "the state of the app could not be written");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nav::Page;

    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("clove-phone-{name}-{}", std::process::id()));
        // A test that cannot make its folder fails on the next line anyway.
        let _ = std::fs::create_dir_all(&folder);
        folder
    }

    #[test]
    fn what_was_saved_comes_back() {
        let folder = folder("back");
        let store = Store::in_folder(&folder);
        let mut saved = Saved {
            scheme: ColorScheme::Hell,
            ..Saved::default()
        };
        saved.nav.open(Page::Reader(3));

        store.save(&saved);

        assert_eq!(store.load(), saved);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_damaged_file_gives_a_fresh_start() {
        let folder = folder("damaged");
        let _ = std::fs::write(folder.join(FILE), b"{nonsense");

        assert_eq!(Store::in_folder(&folder).load(), Saved::default());
        let _ = std::fs::remove_dir_all(folder);
    }
}
