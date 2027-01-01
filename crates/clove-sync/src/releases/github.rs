//! The releases of the project on GitHub. No token is sent, nothing about the user or the PC.
//! HTTPS only, with limits for time and size.

use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
    time::Duration,
};

use clove_core::release::Release;
use ureq::{
    Agent, Body,
    http::Response,
    tls::{RootCerts, TlsConfig},
};

use super::{Progress, Releases, UpdateError};
use crate::connect::provider;

const RELEASES: &str = "https://api.github.com/repos/kiranfin/CloveMail/releases?per_page=10";
/// GitHub asks every client to name itself.
const AGENT: &str = "CloveMail";

const CONNECT: Duration = Duration::from_secs(15);
const SMALL: Duration = Duration::from_secs(30);
/// The installer may take long on a slow line, but not forever.
const LARGE: Duration = Duration::from_mins(20);

const MOST_ANSWER_BYTES: u64 = 1024 * 1024;
const MOST_SMALL_BYTES: u64 = 64 * 1024;
const MOST_INSTALLER_BYTES: u64 = 200 * 1024 * 1024;
const PIECE: usize = 64 * 1024;

/// Asks GitHub.
#[derive(Debug, Default, Clone, Copy)]
pub struct GitHubReleases;

impl Releases for GitHubReleases {
    fn latest(&self) -> Result<Release, UpdateError> {
        let answer = get(RELEASES, MOST_ANSWER_BYTES)?;
        Release::newest_of_list(&answer).ok_or(UpdateError::Answer)
    }

    fn small_file(&self, release: &Release, name: &str) -> Result<Vec<u8>, UpdateError> {
        get(&release.file_address(name), MOST_SMALL_BYTES)
    }

    fn installer(
        &self,
        release: &Release,
        into: &Path,
        progress: &Progress,
    ) -> Result<(), UpdateError> {
        let address = release.file_address(&release.installer_name());
        let mut response = call(&address, LARGE)?;
        let total = response.body().content_length();
        let body = response.body_mut().as_reader();
        let file = File::create(into)?;
        copy(body, file, total, MOST_INSTALLER_BYTES, progress)
    }
}

/// A client that trusts the certificates Windows trusts.
fn agent(limit: Duration) -> Agent {
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(provider())
        .build();
    Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .user_agent(AGENT)
        .timeout_connect(Some(CONNECT))
        .timeout_global(Some(limit))
        .build()
        .into()
}

fn call(address: &str, limit: Duration) -> Result<Response<Body>, UpdateError> {
    agent(limit)
        .get(address)
        .call()
        .map_err(|error| UpdateError::Unreachable(error.to_string()))
}

/// A small answer, held in memory.
fn get(address: &str, most: u64) -> Result<Vec<u8>, UpdateError> {
    let mut response = call(address, SMALL)?;
    let mut answer = Vec::new();
    let body = response.body_mut().as_reader();
    copy(body, &mut answer, None, most, &Progress::default())?;
    Ok(answer)
}

/// Copies piece by piece, so that the progress moves and a cancel is heard, and no more than
/// `most` bytes. A source that announces more is refused before the first byte.
fn copy(
    mut from: impl Read,
    mut into: impl Write,
    total: Option<u64>,
    most: u64,
    progress: &Progress,
) -> Result<(), UpdateError> {
    if total.is_some_and(|total| total > most) {
        return Err(UpdateError::TooLarge);
    }
    let mut piece = vec![0; PIECE];
    let mut done = 0;
    loop {
        if progress.is_cancelled() {
            return Err(UpdateError::Cancelled);
        }
        let read = match from.read(&mut piece) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(UpdateError::Unreachable(error.to_string())),
        };
        done += read as u64;
        if done > most {
            return Err(UpdateError::TooLarge);
        }
        into.write_all(&piece[..read])?;
        progress.note(done, total);
    }
    into.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_counts_and_stops_when_asked() {
        let progress = Progress::default();
        let data = vec![7; PIECE * 2];
        let size = data.len() as u64;
        let mut out = Vec::new();

        copy(data.as_slice(), &mut out, Some(size), size, &progress).unwrap();

        assert_eq!(out, data);
        assert_eq!(progress.percent(), Some(100));
        progress.cancel();
        let stopped = copy(data.as_slice(), &mut Vec::new(), None, size, &progress);
        assert!(matches!(stopped, Err(UpdateError::Cancelled)));
    }

    #[test]
    fn a_file_that_is_too_large_is_refused() {
        let data = vec![7; PIECE + 1];
        let most = PIECE as u64;
        let progress = Progress::default();
        // Once found out while reading, once because the source says so.
        for total in [None, Some(most + 1)] {
            let mut out = Vec::new();

            let result = copy(data.as_slice(), &mut out, total, most, &progress);

            assert!(matches!(result, Err(UpdateError::TooLarge)), "{total:?}");
            assert!(out.len() <= PIECE);
        }
    }

    #[test]
    fn a_line_that_breaks_is_no_file_problem() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::ErrorKind::ConnectionReset.into())
            }
        }

        let result = copy(Broken, &mut Vec::new(), None, 1, &Progress::default());

        assert!(matches!(result, Err(UpdateError::Unreachable(_))));
    }

    #[test]
    fn only_https_is_asked() {
        let error = get("http://127.0.0.1:9/", 10).unwrap_err();

        let said = error.to_string().to_lowercase();
        assert!(said.contains("https"), "{said}");
    }
}
