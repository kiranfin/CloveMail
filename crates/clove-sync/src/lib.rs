//! How the app reaches mail servers: IMAP over TLS, and the passwords for it. Nothing here
//! writes an address, a password or an answer of a server into an error or the log.

mod connect;
mod error;
mod vault;

#[cfg(test)]
mod fake_server;

pub use connect::{Connector, Session};
pub use error::{ConnectError, VaultError};
pub use secrecy::SecretString;
pub use vault::Vault;
