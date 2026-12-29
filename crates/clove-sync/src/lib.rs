//! How the app reaches the network: mail servers over IMAP with TLS, the passwords for them,
//! and pictures of mails from the web after a click. Nothing here writes an address, a password or an answer of a server into an error or the log.

mod connect;
mod error;
mod imap;
mod load;
mod pass;
mod read;
mod vault;
mod web;
mod worker;

#[cfg(test)]
mod fake_server;
#[cfg(test)]
mod testing;

pub use connect::{Connector, Session};
pub use error::{ConnectError, SyncError, VaultError};
pub use secrecy::SecretString;
pub use vault::Vault;
pub use web::{WebPicture, web_pictures};
pub use worker::{EventSender, Events, Loaded, SyncEvent, SyncState, Syncer, events};
