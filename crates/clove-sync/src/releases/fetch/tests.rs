use std::{
    fmt::Write as _,
    sync::atomic::{AtomicUsize, Ordering},
};

use ring::{
    digest::{SHA256, digest},
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair as _},
};

use super::*;

const INSTALLER: &str = "CloveMail-1.1.0-setup.exe";

/// A source with whatever a test puts into it.
struct Source {
    sums: Vec<u8>,
    signature: Vec<u8>,
    installer: Vec<u8>,
    /// The download breaks off with this after a part was written.
    breaks: Option<fn() -> UpdateError>,
    /// How often the installer was asked for.
    asked: AtomicUsize,
}

impl Source {
    fn new(sums: Vec<u8>, signature: Vec<u8>, installer: &[u8]) -> Self {
        Self {
            sums,
            signature,
            installer: installer.to_vec(),
            breaks: None,
            asked: AtomicUsize::new(0),
        }
    }
}

impl Releases for Source {
    fn latest(&self) -> Result<Release, UpdateError> {
        Ok(release())
    }

    fn small_file(&self, _: &Release, name: &str) -> Result<Vec<u8>, UpdateError> {
        Ok(if name == SUMS_FILE {
            self.sums.clone()
        } else {
            self.signature.clone()
        })
    }

    fn installer(&self, _: &Release, into: &Path, _: &Progress) -> Result<(), UpdateError> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        fs::write(into, &self.installer)?;
        self.breaks.map_or(Ok(()), |error| Err(error()))
    }
}

fn release() -> Release {
    Release::from_answer(br#"{"tag_name":"v1.1.0"}"#).unwrap()
}

fn key_pair() -> (Ed25519KeyPair, PublicKey) {
    let document = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
    let pair = Ed25519KeyPair::from_pkcs8(document.as_ref()).unwrap();
    let key = PublicKey(pair.public_key().as_ref().try_into().ok());
    (pair, key)
}

fn sums_for(name: &str, content: &[u8]) -> Vec<u8> {
    let mut hex = String::new();
    for byte in digest(&SHA256, content).as_ref() {
        let _ = write!(hex, "{byte:02x}");
    }
    format!("{hex}  {name}\n").into_bytes()
}

/// A signed release as the workflow makes it, for the installer `name`.
fn signed(pair: &Ed25519KeyPair, name: &str) -> Source {
    let installer = b"the new Clove Mail";
    let sums = sums_for(name, installer);
    let signature = pair.sign(&sums).as_ref().to_vec();
    Source::new(sums, signature, installer)
}

/// Runs the whole load and says what happened and whether a file is left.
fn load(
    source: &Source,
    key: &PublicKey,
    progress: &Progress,
) -> (Result<PathBuf, UpdateError>, bool) {
    static FOLDERS: AtomicUsize = AtomicUsize::new(0);
    let number = FOLDERS.fetch_add(1, Ordering::Relaxed);
    let name = format!("clove-update-{}-{number}", std::process::id());
    let folder = std::env::temp_dir().join(name);
    let result = load_installer(source, &release(), &folder, key, progress);
    let left = folder.join(INSTALLER).exists();
    let _ = fs::remove_dir_all(folder);
    (result, left)
}

/// Loads and expects a refusal that leaves nothing behind.
fn refused(source: &Source, key: &PublicKey) -> UpdateError {
    let (result, left) = load(source, key, &Progress::default());
    assert!(!left, "a file is left after {result:?}");
    result.unwrap_err()
}

#[test]
fn a_signed_installer_is_kept() {
    let (pair, key) = key_pair();

    let (result, left) = load(&signed(&pair, INSTALLER), &key, &Progress::default());

    assert!(result.is_ok() && left, "{result:?}");
}

#[test]
fn a_release_signed_by_openssl_is_kept() {
    let key = PublicKey::from_pem(include_str!("../testdata/pub.pem"));
    let source = Source::new(
        include_bytes!("../testdata/SHA256SUMS.txt").to_vec(),
        include_bytes!("../testdata/SHA256SUMS.txt.sig").to_vec(),
        b"the new Clove Mail",
    );

    let (result, _) = load(&source, &key, &Progress::default());

    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn another_key_or_a_wrong_signature_loads_nothing() {
    let (pair, key) = key_pair();
    let (_, other) = key_pair();
    let mut broken = signed(&pair, INSTALLER);
    broken.signature[0] ^= 1;

    for (source, key) in [(signed(&pair, INSTALLER), other), (broken, key)] {
        let error = refused(&source, &key);
        assert!(matches!(error, UpdateError::Signature), "{error:?}");
        assert_eq!(source.asked.load(Ordering::Relaxed), 0);
    }
}

#[test]
fn a_changed_installer_is_deleted() {
    let (pair, key) = key_pair();
    let mut source = signed(&pair, INSTALLER);
    source.installer = b"something else".to_vec();

    let error = refused(&source, &key);

    assert!(matches!(error, UpdateError::Checksum), "{error:?}");
}

#[test]
fn an_old_installer_under_a_new_number_is_not_loaded() {
    let (pair, key) = key_pair();
    let source = signed(&pair, "CloveMail-1.0.0-setup.exe");

    let error = refused(&source, &key);

    assert!(matches!(error, UpdateError::NotListed), "{error:?}");
    assert_eq!(source.asked.load(Ordering::Relaxed), 0);
}

#[test]
fn a_download_that_is_too_large_or_breaks_off_leaves_nothing() {
    let (pair, key) = key_pair();
    for breaks in [(|| UpdateError::TooLarge) as fn() -> UpdateError, || {
        UpdateError::Unreachable("cut off".into())
    }] {
        let mut source = signed(&pair, INSTALLER);
        source.breaks = Some(breaks);

        let error = refused(&source, &key);

        assert_eq!(error.to_string(), breaks().to_string());
    }
}

#[test]
fn a_cancelled_download_leaves_nothing() {
    let (pair, key) = key_pair();
    let progress = Progress::default();
    progress.cancel();

    let (result, left) = load(&signed(&pair, INSTALLER), &key, &progress);

    assert!(matches!(result, Err(UpdateError::Cancelled)), "{result:?}");
    assert!(!left);
}
