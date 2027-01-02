//! Refresh tokens of the logins through the browser. A Credential Manager entry holds only
//! 2560 bytes and a token of Microsoft can be longer, so a token lies in pieces, and one small
//! entry says how many there are. A new token is written beside the old one before that entry
//! changes, so that there is a whole token at every moment.

use clove_core::mail::AccountSettings;
#[cfg(not(target_os = "android"))]
use keyring::{Entry, Error};
#[cfg(target_os = "android")]
use keyring_core::{Entry, Error};
use secrecy::{ExposeSecret, SecretString};

use super::{Vault, failed, one_at_a_time};
use crate::VaultError;

/// The bytes of one piece, below what Windows takes.
const PIECE: usize = 2400;
/// Pieces that are always looked for when removing, so that a gap leaves nothing behind.
const SURE: u16 = 8;

/// What the small entry says about a saved token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Label {
    /// Which of the two sets of pieces is in use.
    set: u8,
    pieces: u16,
    length: u32,
    sum: u64,
}

impl Label {
    fn write(self) -> Vec<u8> {
        let mut bytes = vec![self.set];
        bytes.extend(self.pieces.to_le_bytes());
        bytes.extend(self.length.to_le_bytes());
        bytes.extend(self.sum.to_le_bytes());
        bytes
    }

    fn read(bytes: &[u8]) -> Option<Self> {
        let (&set, rest) = bytes.split_first()?;
        let (pieces, rest) = rest.split_first_chunk()?;
        let (length, sum) = rest.split_first_chunk()?;
        Some(Self {
            set,
            pieces: u16::from_le_bytes(*pieces),
            length: u32::from_le_bytes(*length),
            sum: u64::from_le_bytes(sum.try_into().ok()?),
        })
    }
}

/// FNV-1a. It only has to notice pieces that do not belong together, nobody attacks it.
fn sum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |sum, byte| {
        (sum ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl Vault {
    /// Saves the refresh token of an account, over an older one.
    ///
    /// # Errors
    ///
    /// If Windows cannot save it. The older token then stays.
    pub fn save_token(
        &self,
        account: &AccountSettings,
        token: &SecretString,
    ) -> Result<(), VaultError> {
        let _turn = one_at_a_time();
        let old = self.label(account)?;
        let set = old.map_or(0, |label| 1 - label.set.min(1));
        let bytes = token.expose_secret().as_bytes();
        let mut pieces = 0;
        for piece in bytes.chunks(PIECE) {
            let entry = self.piece(account, set, pieces)?;
            entry.set_secret(piece).map_err(failed)?;
            pieces += 1;
        }
        let label = Label {
            set,
            pieces,
            length: u32::try_from(bytes.len()).map_err(|_| VaultError)?,
            sum: sum(bytes),
        };
        let entry = self.label_entry(account)?;
        entry.set_secret(&label.write()).map_err(failed)?;
        if let Some(old) = old {
            self.drop_pieces(account, old.set)?;
        }
        Ok(())
    }

    /// The refresh token of an account. `None` if none is saved or only a part of one, both
    /// mean that the user has to log in again.
    ///
    /// # Errors
    ///
    /// If Windows cannot read it.
    pub fn load_token(
        &self,
        account: &AccountSettings,
    ) -> Result<Option<SecretString>, VaultError> {
        let _turn = one_at_a_time();
        let Some(label) = self.label(account)? else {
            return Ok(None);
        };
        let mut bytes = Vec::new();
        for number in 0..label.pieces {
            match self.piece(account, label.set, number)?.get_secret() {
                Ok(piece) => bytes.extend(piece),
                Err(Error::NoEntry) => break,
                Err(error) => return Err(failed(error)),
            }
        }
        let whole = bytes.len() == label.length as usize && sum(&bytes) == label.sum;
        let token = String::from_utf8(bytes).ok().filter(|_| whole);
        if token.is_none() {
            tracing::warn!("a saved login is incomplete");
        }
        Ok(token.map(SecretString::from))
    }

    /// Removes the refresh token of an account. Having none is fine.
    ///
    /// # Errors
    ///
    /// If Windows cannot remove it.
    pub fn delete_token(&self, account: &AccountSettings) -> Result<(), VaultError> {
        let _turn = one_at_a_time();
        remove(&self.label_entry(account)?)?;
        self.drop_pieces(account, 0)?;
        self.drop_pieces(account, 1)
    }

    fn label(&self, account: &AccountSettings) -> Result<Option<Label>, VaultError> {
        match self.label_entry(account)?.get_secret() {
            Ok(bytes) => Ok(Label::read(&bytes)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(failed(error)),
        }
    }

    /// Removes the pieces of one set.
    fn drop_pieces(&self, account: &AccountSettings, set: u8) -> Result<(), VaultError> {
        for number in 0..u16::MAX {
            if !remove(&self.piece(account, set, number)?)? && number >= SURE {
                break;
            }
        }
        Ok(())
    }

    fn label_entry(&self, account: &AccountSettings) -> Result<Entry, VaultError> {
        self.named_entry(account, " token")
    }

    fn piece(&self, account: &AccountSettings, set: u8, number: u16) -> Result<Entry, VaultError> {
        self.named_entry(account, &format!(" token {set}.{number}"))
    }
}

/// Whether there was something to remove.
fn remove(entry: &Entry) -> Result<bool, VaultError> {
    match entry.delete_credential() {
        Ok(()) => Ok(true),
        Err(Error::NoEntry) => Ok(false),
        Err(error) => Err(failed(error)),
    }
}

#[cfg(test)]
mod tests;
