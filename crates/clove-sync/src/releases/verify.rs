//! Whether a file is the one that was signed for this program: an Ed25519 signature over the
//! checksums, and the SHA-256 of the installer that they name.

use std::{fs::File, io, path::Path};

use ring::{
    digest::{Context, SHA256},
    signature::{ED25519, UnparsedPublicKey},
};
use rustls::pki_types::{SubjectPublicKeyInfoDer, pem::PemObject as _};

use super::UpdateError;

/// What stands before the 32 bytes of an Ed25519 key in the form `openssl` writes (RFC 8410).
const ED25519_HEAD: [u8; 12] = [
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];

/// The key that a release has to be signed with. A key that could not be read accepts
/// nothing.
#[derive(Debug, Clone)]
pub struct PublicKey(pub(super) Option<[u8; 32]>);

impl PublicKey {
    /// Reads the key as `openssl pkey -pubout` writes it.
    #[must_use]
    pub fn from_pem(pem: &str) -> Self {
        let key = SubjectPublicKeyInfoDer::from_pem_slice(pem.as_bytes())
            .ok()
            .and_then(|info| info.strip_prefix(&ED25519_HEAD)?.try_into().ok());
        if key.is_none() {
            tracing::warn!("the update key cannot be read");
        }
        Self(key)
    }

    /// Checks that `signature` belongs to `message`.
    pub(super) fn verify(&self, message: &[u8], signature: &[u8]) -> Result<(), UpdateError> {
        let key = self.0.as_ref().ok_or(UpdateError::Signature)?;
        UnparsedPublicKey::new(&ED25519, key)
            .verify(message, signature)
            .map_err(|_| UpdateError::Signature)
    }
}

/// Whether the file at `path` has this SHA-256.
pub(super) fn has_hash(path: &Path, expected: &[u8; 32]) -> Result<(), UpdateError> {
    let mut hash = Context::new(&SHA256);
    io::copy(&mut File::open(path)?, &mut Hashing(&mut hash))?;
    if hash.finish().as_ref() == expected {
        Ok(())
    } else {
        Err(UpdateError::Checksum)
    }
}

/// Lets `io::copy` feed a hash.
struct Hashing<'a>(&'a mut Context);

impl io::Write for Hashing<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made with `openssl genpkey -algorithm ed25519` and `openssl pkeyutl -sign -rawin`, as
    // the release workflow signs. The private key was thrown away.
    const KEY: &str = include_str!("testdata/pub.pem");
    const SUMS: &[u8] = include_bytes!("testdata/SHA256SUMS.txt");
    const SIGNATURE: &[u8] = include_bytes!("testdata/SHA256SUMS.txt.sig");

    #[test]
    fn a_signature_of_openssl_is_accepted() {
        let key = PublicKey::from_pem(KEY);

        assert!(key.verify(SUMS, SIGNATURE).is_ok());
        let changed = [SUMS, b" "].concat();
        assert!(key.verify(&changed, SIGNATURE).is_err());
        assert!(key.verify(SUMS, &SIGNATURE[..63]).is_err());
    }

    #[test]
    fn a_key_that_cannot_be_read_accepts_nothing() {
        let cut = KEY.replace("MCow", "MCo");
        for pem in ["", "not a key", &cut] {
            let key = PublicKey::from_pem(pem);
            assert!(key.verify(SUMS, SIGNATURE).is_err(), "{pem}");
        }
    }
}
