//! What a release of Clove Mail is: its version, the names of its files, and whether it is worth
//! offering. Whatever GitHub answers is untrusted, so the addresses are built here from a tag
//! that has to look exactly like ours, and are never taken from the answer.

mod notes;

use std::fmt;

use serde::Deserialize;

pub use notes::{NoteBlock, release_notes};

/// The page of the project.
pub const PROJECT_PAGE: &str = "https://github.com/kiranfin/CloveMail";

/// The checksums of the files of a release.
pub const SUMS_FILE: &str = "SHA256SUMS.txt";
/// The signature of [`SUMS_FILE`].
pub const SIGNATURE_FILE: &str = "SHA256SUMS.txt.sig";

/// A version `major.minor.patch`, ordered by its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Version {
    /// Reads three numbers with dots between them and nothing else, so that no other text
    /// ever gets into a file name or an address.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let mut number = || {
            let part = parts.next()?;
            let digits = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            part.parse::<u64>().ok().filter(|_| digits)
        };
        let version = Self {
            major: number()?,
            minor: number()?,
            patch: number()?,
        };
        parts.next().is_none().then_some(version)
    }

    /// The version of a tag. A release of the same version that was built again,
    /// `v1.1.0-build.42`, counts as that version.
    fn of_tag(tag: &str) -> Option<Self> {
        let rest = tag.strip_prefix('v')?;
        let version = match rest.split_once("-build.") {
            Some((version, run)) if !run.is_empty() && run.bytes().all(|b| b.is_ascii_digit()) => {
                version
            }
            Some(_) => return None,
            None => rest,
        };
        Self::parse(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// A published release, as far as the app reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    tag: String,
    /// The version of the tag.
    pub version: Version,
    /// What the release says about itself, untrusted.
    pub notes: String,
}

/// The fields of GitHub's answer that are used, the rest is never looked at.
#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    body: Option<String>,
    #[serde(default)]
    draft: bool,
}

impl Release {
    /// Reads one release as GitHub describes it.
    #[must_use]
    pub fn from_answer(json: &[u8]) -> Option<Self> {
        Self::read(serde_json::from_slice(json).ok()?)
    }

    /// The highest version of the list of releases, the newest build of it. Pre-releases count:
    /// everything below 1.0.0 is one, and `releases/latest` of GitHub leaves those out.
    #[must_use]
    pub fn newest_of_list(json: &[u8]) -> Option<Self> {
        let answers: Vec<Answer> = serde_json::from_slice(json).ok()?;
        let releases = answers.into_iter().filter(|answer| !answer.draft);
        // GitHub lists the newest first, and `max_by_key` keeps the last of equal versions.
        let releases: Vec<Self> = releases.filter_map(Self::read).collect();
        releases
            .into_iter()
            .rev()
            .max_by_key(|release| release.version)
    }

    fn read(answer: Answer) -> Option<Self> {
        let version = Version::of_tag(&answer.tag_name)?;
        Some(Self {
            tag: answer.tag_name,
            version,
            notes: answer.body.unwrap_or_default(),
        })
    }

    /// The name of the installer. The version is part of the signed name, so an old installer
    /// cannot pass as a new one.
    #[must_use]
    pub fn installer_name(&self) -> String {
        format!("CloveMail-{}-setup.exe", self.version)
    }

    /// Where a file of this release is loaded from.
    #[must_use]
    pub fn file_address(&self, file: &str) -> String {
        format!("{PROJECT_PAGE}/releases/download/{}/{file}", self.tag)
    }

    /// The page of the release, for the browser.
    #[must_use]
    pub fn page(&self) -> String {
        format!("{PROJECT_PAGE}/releases/tag/{}", self.tag)
    }
}

/// The SHA-256 that the checksums name for `file`. A line reads `<64 hex digits>  <name>`.
#[must_use]
pub fn checksum_of(sums: &str, file: &str) -> Option<[u8; 32]> {
    let mut lines = sums.lines().filter_map(|line| line.split_once("  "));
    let (hex, _) = lines.find(|(_, name)| *name == file)?;
    let mut hash = [0; 32];
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    for (byte, pair) in hash.iter_mut().zip(hex.as_bytes().chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(hash)
}

/// Whether `release` is offered to a program of the version `current`: it has to be newer, and
/// a version the user has skipped is only offered again when asked for `by_hand`.
#[must_use]
pub fn is_offered(
    release: Version,
    current: Version,
    skipped: Option<&str>,
    by_hand: bool,
) -> bool {
    release > current && (by_hand || skipped.and_then(Version::parse) != Some(release))
}

#[cfg(test)]
mod tests;
