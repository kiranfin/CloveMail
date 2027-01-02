//! How the app reaches the network: mail servers over IMAP and SMTP with TLS, the logins for them,
//! pictures of mails from the web after a click, and new versions of the program. Nothing here writes
//! an address, a password or an answer of a server into an error or the log.

mod arrival;
mod change;
mod connect;
mod empty;
mod error;
mod folder_edit;
mod follow;
mod foreign;
mod imap;
mod judge;
mod load;
mod oauth;
mod pass;
mod patience;
mod proof;
mod push;
mod read;
mod releases;
mod search;
mod send;
mod senses;
mod slots;
mod sweep;
mod vault;
mod web;
mod worker;

#[cfg(test)]
mod fake_server;
#[cfg(test)]
mod log_tests;
#[cfg(test)]
mod testing;

pub use connect::{Connector, Session};
pub use error::{ConnectError, SyncError, VaultError};
pub use folder_edit::FolderEdit;
pub use foreign::{ForeignDraft, ForeignFile, read_draft};
pub use oauth::{
    LOGIN_PATIENCE, Login, LoginError, PendingLogin, Provider, TokenError, TokenKeeper, Tokens,
    sign_in,
};
pub use proof::Proof;
pub use releases::{GitHubReleases, Progress, PublicKey, Releases, UpdateError, load_installer};
pub use secrecy::SecretString;
pub use send::{
    BuildError, Built, DraftUpload, Outgoing, OutgoingFile, build_mail, new_message_id,
};
pub use vault::Vault;
#[cfg(target_os = "android")]
pub use vault::use_android_keystore;
pub use web::{WebPicture, web_pictures};
pub(crate) use worker::Surroundings;
pub use worker::{
    EventSender, Events, Fetched, FetchedFiles, Loaded, Searched, SyncEvent, SyncState, Syncer,
    Uploading, events,
};
