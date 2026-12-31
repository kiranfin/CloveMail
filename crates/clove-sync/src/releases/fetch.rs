//! Loads the installer of a release and only keeps it if it is what was signed.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use clove_core::release::{Release, SIGNATURE_FILE, SUMS_FILE, checksum_of};

use super::{Progress, PublicKey, Releases, UpdateError, verify::has_hash};

/// Loads the installer of `release` into `folder` and checks it against the signed checksums.
/// The signature is checked before the installer is loaded. Anything that does not hold
/// leaves no file behind.
///
/// Blocks until then, so it is for a thread that may wait.
///
/// # Errors
///
/// Says why there is no installer that may be started.
pub fn load_installer(
    releases: &dyn Releases,
    release: &Release,
    folder: &Path,
    key: &PublicKey,
    progress: &Progress,
) -> Result<PathBuf, UpdateError> {
    let expected = signed_hash(releases, release, key)?;
    fs::create_dir_all(folder)?;
    let path = folder.join(release.installer_name());
    let loaded = releases.installer(release, &path, progress);
    let checked = loaded.and_then(|()| {
        if progress.is_cancelled() {
            return Err(UpdateError::Cancelled);
        }
        has_hash(&path, &expected)
    });
    match checked {
        Ok(()) => Ok(path),
        Err(error) => {
            discard(&path);
            Err(error)
        }
    }
}

/// The SHA-256 the installer has to have, taken from checksums that carry our signature.
fn signed_hash(
    releases: &dyn Releases,
    release: &Release,
    key: &PublicKey,
) -> Result<[u8; 32], UpdateError> {
    let sums = releases.small_file(release, SUMS_FILE)?;
    let signature = releases.small_file(release, SIGNATURE_FILE)?;
    key.verify(&sums, &signature)?;
    // The version is in the name, so the checksums of an old release do not name it.
    let name = release.installer_name();
    std::str::from_utf8(&sums)
        .ok()
        .and_then(|sums| checksum_of(sums, &name))
        .ok_or(UpdateError::NotListed)
}

fn discard(path: &Path) {
    if let Err(error) = fs::remove_file(path)
        && error.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(%error, "a download that failed stays");
    }
}

#[cfg(test)]
mod tests;
