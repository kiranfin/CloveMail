//! How the app reaches mail servers: IMAP over TLS, and the passwords for it. Nothing here
//! writes an address, a password or an answer of a server into an error or the log.

mod connect;
mod error;
mod imap;
mod pass;
mod read;
mod vault;
mod worker;

#[cfg(test)]
mod fake_server;
#[cfg(test)]
mod testing;

pub use connect::{Connector, Session};
pub use error::{ConnectError, SyncError, VaultError};
pub use secrecy::SecretString;
pub use vault::Vault;
pub use worker::{EventSender, Events, SyncEvent, SyncState, Syncer, events};
