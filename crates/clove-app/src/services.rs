//! What the app reaches outside its window: the mail servers, the sync and the Credential
//! Manager, and newer versions of the program.

#[cfg(feature = "driver")]
mod local_releases;
mod updates;

use std::{path::PathBuf, sync::Arc};

use crate::comfort::Comfort;

pub use clove_flow::servers::{Live, Servers};
pub use updates::{Installer, UpdateServices};

/// What a window of the app works with besides its settings.
pub struct Services {
    /// Asks what Windows is set to, at the start and when the window comes to the front.
    pub ask_windows: Arc<dyn Fn() -> Comfort>,
    /// The file of the mail database.
    pub database: PathBuf,
    /// Servers and passwords.
    pub servers: Arc<dyn Servers>,
    /// Newer versions of the program and Setup.
    pub updates: UpdateServices,
}
