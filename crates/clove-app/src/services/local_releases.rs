//! Releases from a folder instead of GitHub, in builds that can be driven by a script: for
//! screenshots and for a whole update tried on one PC. Set `CLOVE_RELEASES` to the folder.
//! It holds `latest.json` as GitHub would answer, the files of the release, `update-key.pub`,
//! and, to see the progress, an empty file `slow`.

use std::{
    fs,
    io::{Read as _, Write as _},
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use clove_core::release::Release;
use clove_sync::{Progress, PublicKey, Releases, UpdateError};

const PIECE: usize = 64 * 1024;
/// How long each piece takes when the folder holds `slow`.
const PAUSE: Duration = Duration::from_millis(60);

/// The folder of releases that stands in for GitHub.
pub(super) struct LocalReleases(pub(super) PathBuf);

impl LocalReleases {
    /// The key of the folder, which signs its files.
    pub(super) fn key(&self) -> PublicKey {
        let pem = fs::read_to_string(self.0.join("update-key.pub")).unwrap_or_default();
        PublicKey::from_pem(&pem)
    }
}

impl Releases for LocalReleases {
    fn latest(&self) -> Result<Release, UpdateError> {
        let answer = fs::read(self.0.join("latest.json"));
        let answer = answer.map_err(|error| UpdateError::Unreachable(error.to_string()))?;
        Release::from_answer(&answer).ok_or(UpdateError::Answer)
    }

    fn small_file(&self, _: &Release, name: &str) -> Result<Vec<u8>, UpdateError> {
        let read = fs::read(self.0.join(name));
        read.map_err(|error| UpdateError::Unreachable(error.to_string()))
    }

    fn installer(
        &self,
        release: &Release,
        into: &Path,
        progress: &Progress,
    ) -> Result<(), UpdateError> {
        let from = self.0.join(release.installer_name());
        let slow = self.0.join("slow").exists();
        let total = fs::metadata(&from)?.len();
        let (mut from, mut into) = (fs::File::open(from)?, fs::File::create(into)?);
        let mut piece = vec![0; PIECE];
        let mut done = 0;
        loop {
            if progress.is_cancelled() {
                return Err(UpdateError::Cancelled);
            }
            let read = from.read(&mut piece)?;
            if read == 0 {
                return Ok(());
            }
            into.write_all(&piece[..read])?;
            done += read as u64;
            progress.note(done, Some(total));
            if slow {
                thread::sleep(PAUSE);
            }
        }
    }
}
