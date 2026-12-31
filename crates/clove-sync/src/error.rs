//! What can go wrong on the way to a server. The kinds are what the user can act on. What a
//! server or a certificate says is left out, since it can name the user.

use std::io;

use clove_core::mail::AccountError;
use clove_store::StoreError;
use thiserror::Error;

/// Why there is no logged in connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ConnectError {
    /// The settings cannot be used to connect at all.
    #[error(transparent)]
    Settings(AccountError),
    /// Nothing answers there: no such name, no network or a closed port.
    #[error("the server cannot be reached ({0})")]
    Unreachable(io::ErrorKind),
    /// The server took too long.
    #[error("the server did not answer in time")]
    Timeout,
    /// The server cannot prove that it is the one asked for. Nothing was sent to it.
    #[error("the certificate of the server is not trusted")]
    Certificate,
    /// No secured line could be set up, often because of a wrong port.
    #[error("no secure connection could be set up")]
    Tls,
    /// The server has no `STARTTLS`, and without it nothing is said.
    #[error("the server offers no encryption")]
    NoStartTls,
    /// The server turned the connection away, or does not speak IMAP.
    #[error("the server refused the connection")]
    Refused,
    /// Wrong user name or password, or IMAP is switched off for the account.
    #[error("the login was rejected")]
    Rejected,
    /// The login through the browser is not valid any more. Only a new one helps.
    #[error("the login through the browser has expired")]
    Expired,
    /// The line broke off.
    #[error("the connection was lost")]
    Lost,
    /// The server has no room left for this mailbox.
    #[error("the mailbox is full")]
    Full,
}

impl ConnectError {
    /// Trying again cannot help, the user has to do something about the login first. A wrong
    /// proof that is tried again and again can lock the account.
    #[must_use]
    pub fn needs_user(self) -> bool {
        matches!(self, Self::Rejected | Self::Expired)
    }
}

/// Why the inbox of an account is not up to date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SyncError {
    /// The way to the server failed.
    #[error(transparent)]
    Connect(#[from] ConnectError),
    /// The local database failed.
    #[error("the database failed")]
    Database,
    /// Nothing more can be written on this PC.
    #[error("the disk is full")]
    DiskFull,
    /// There is no saved password to log in with.
    #[error("no saved password")]
    NoPassword,
    /// What was asked for is not on the server any more.
    #[error("the mail is not on the server")]
    Gone,
    /// The draft cannot be written as a mail, for example because of the sender address.
    #[error("the draft cannot be written as a mail")]
    Unwritable,
}

impl From<StoreError> for SyncError {
    fn from(error: StoreError) -> Self {
        tracing::warn!(%error, "the database failed");
        if error.disk_full() {
            Self::DiskFull
        } else {
            Self::Database
        }
    }
}

/// Why the Windows Credential Manager could not do something. Holds nothing else on purpose:
/// the errors below it can carry the password itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the Credential Manager failed")]
pub struct VaultError;
