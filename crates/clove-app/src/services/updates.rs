//! What updating needs of the outside: where releases are, the key they are signed with, and
//! Setup, which replaces the program once Clove Mail has ended.

use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex, PoisonError},
};

use clove_sync::{GitHubReleases, PublicKey, Releases};

/// The public half of the key that every release is signed with. `release.yml` checks each
/// signature against the same file.
const UPDATE_KEY: &str = include_str!("../../../../installer/update-key.pub");

/// Without the first two Setup would ask for an answer. Without `/NOCLOSEAPPLICATIONS` it
/// would close on its own whatever holds the file. `/CLOVEUPDATE` makes it open Clove Mail
/// again.
const SETUP_SWITCHES: [&str; 4] = [
    "/SILENT",
    "/NORESTART",
    "/NOCLOSEAPPLICATIONS",
    "/CLOVEUPDATE=1",
];

/// Starts Setup, which replaces the installed Clove Mail.
pub trait Installer: Send + Sync {
    /// Whether this Clove Mail was set up by Setup, and is not the portable program, which
    /// cannot replace itself.
    fn is_installed(&self) -> bool;

    /// Starts Setup without waiting for it.
    ///
    /// # Errors
    ///
    /// Fails if it cannot be started.
    fn start(&self, setup: &Path) -> io::Result<()>;
}

/// Inno Setup on this PC.
struct WindowsInstaller;

impl Installer for WindowsInstaller {
    fn is_installed(&self) -> bool {
        // Setup puts its uninstaller beside the program, the portable program has none.
        let program = std::env::current_exe().ok();
        let folder = program.as_deref().and_then(Path::parent);
        folder.is_some_and(|folder| folder.join("unins000.exe").is_file())
    }

    fn start(&self, setup: &Path) -> io::Result<()> {
        let mut command = Command::new(setup);
        command.args(SETUP_SWITCHES);
        // Not in the program's folder, which Setup is about to replace.
        if let Some(folder) = setup.parent() {
            command.current_dir(folder);
        }
        command.spawn().map(drop)
    }
}

/// What updating needs. Clones share the installer that waits.
#[derive(Clone)]
pub struct UpdateServices {
    /// Where newer versions are.
    pub releases: Arc<dyn Releases>,
    /// Sets them up.
    pub installer: Arc<dyn Installer>,
    /// What releases are signed with.
    pub key: PublicKey,
    /// The installer to start once Clove Mail has ended.
    pub pending: Arc<Mutex<Option<PathBuf>>>,
}

impl UpdateServices {
    /// The releases of the project on GitHub and Setup on this PC.
    #[must_use]
    pub fn system() -> Self {
        #[cfg(feature = "driver")]
        if let Some(folder) = std::env::var_os("CLOVE_RELEASES") {
            return Self::from_folder(folder.into());
        }
        Self::with(Arc::new(GitHubReleases), PublicKey::from_pem(UPDATE_KEY))
    }

    /// A folder in place of GitHub, with a key of its own, for screenshots and trials.
    #[cfg(feature = "driver")]
    fn from_folder(folder: PathBuf) -> Self {
        let releases = super::local_releases::LocalReleases(folder);
        let key = releases.key();
        Self::with(Arc::new(releases), key)
    }

    fn with(releases: Arc<dyn Releases>, key: PublicKey) -> Self {
        Self {
            releases,
            installer: Arc::new(WindowsInstaller),
            key,
            pending: Arc::default(),
        }
    }

    /// Remembers the installer that is started once Clove Mail has ended.
    pub(crate) fn start_at_the_end(&self, setup: PathBuf) {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        *pending = Some(setup);
    }

    /// Starts that installer, if there is one. Called when nothing of Clove Mail is open any
    /// more, so that the program file is free.
    pub(crate) fn start_pending(&self) {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(setup) = pending.take()
            && let Err(error) = self.installer.start(&setup)
        {
            tracing::error!(%error, "Setup did not start");
        }
    }
}
