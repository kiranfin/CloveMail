//! Releases and Setup that stand in for GitHub and Windows. The files of version 9.0.0 are
//! signed with a key made by `openssl` for the tests, its private half was thrown away.

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use clove_app::services::{Installer, UpdateServices};
use clove_core::release::{Release, SIGNATURE_FILE};
use clove_sync::{Progress, PublicKey, Releases, UpdateError};

const KEY: &str = include_str!("testdata/update-key.pem");
const SUMS: &[u8] = include_bytes!("testdata/SHA256SUMS.txt");
const SIGNATURE: &[u8] = include_bytes!("testdata/SHA256SUMS.txt.sig");
/// What the checksums are signed for.
const INSTALLER: &[u8] = b"made up installer";

/// Nothing is published until a test says so, and the app cannot reach it then.
#[derive(Default)]
pub struct FakeReleases {
    /// The newest version there is, `None` without a connection.
    pub latest: Mutex<Option<&'static str>>,
    /// How often the newest version was asked for.
    pub asked: AtomicUsize,
    /// The installer that comes is not the one that was signed.
    pub changed: AtomicBool,
    /// The program is the portable one, which Setup cannot replace.
    pub portable: AtomicBool,
    /// The installer that waits for the end of the app.
    pub pending: Arc<Mutex<Option<PathBuf>>>,
}

impl FakeReleases {
    pub fn publish(&self, version: &'static str) {
        *self.latest.lock().unwrap() = Some(version);
    }

    pub fn services(self: &Arc<Self>) -> UpdateServices {
        UpdateServices {
            releases: self.clone(),
            installer: self.clone(),
            key: PublicKey::from_pem(KEY),
            pending: self.pending.clone(),
        }
    }
}

impl Releases for FakeReleases {
    fn latest(&self) -> Result<Release, UpdateError> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        let latest = *self.latest.lock().unwrap();
        let version = latest.ok_or_else(|| UpdateError::Unreachable("offline".into()))?;
        let body = "- Something `new`\u{202e}";
        let answer = serde_json::json!({ "tag_name": format!("v{version}"), "body": body });
        Release::from_answer(answer.to_string().as_bytes()).ok_or(UpdateError::Answer)
    }

    fn small_file(&self, _: &Release, name: &str) -> Result<Vec<u8>, UpdateError> {
        let signature = name == SIGNATURE_FILE;
        Ok(if signature { SIGNATURE } else { SUMS }.to_vec())
    }

    fn installer(&self, _: &Release, into: &Path, _: &Progress) -> Result<(), UpdateError> {
        let changed = self.changed.load(Ordering::Relaxed);
        let content: &[u8] = if changed {
            b"something else"
        } else {
            INSTALLER
        };
        Ok(fs::write(into, content)?)
    }
}

impl Installer for FakeReleases {
    fn is_installed(&self) -> bool {
        !self.portable.load(Ordering::Relaxed)
    }

    fn start(&self, _: &Path) -> io::Result<()> {
        unreachable!("Setup is only started after the app has ended")
    }
}
