//! How a written mail leaves: its bytes, who gets them, the way to the server, the outbox
//! and what is left in the sent and drafts folders. Nothing about this PC goes with it: no computer name, no program name and no
//! folder of an attached file.

mod address;
mod deliver;
mod filer;
mod graph;
mod message;
mod outbox;
mod parts;
mod senders;
mod smtp;
mod test_login;
#[cfg(test)]
mod tests;
mod upload;

use thiserror::Error;

pub use address::new_message_id;
pub(crate) use filer::file;
pub use message::{Built, Outgoing, build_mail};
pub(crate) use outbox::post;
pub use parts::OutgoingFile;
pub(crate) use senders::Senders;
pub use upload::DraftUpload;

/// Why a mail could not be built. It names no address and nothing of the content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BuildError {
    /// An address cannot be written into a mail.
    #[error("an address cannot be used")]
    Address,
    /// Nobody to send it to.
    #[error("no recipient")]
    NoRecipient,
    /// The mail could not be put together.
    #[error("the mail could not be built")]
    Message,
}
