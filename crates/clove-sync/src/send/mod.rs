//! How a written mail leaves: its bytes and who gets them. Nothing about this PC goes into
//! them: no computer name, no program name and no folder of an attached file.

mod address;
mod message;
mod parts;
#[cfg(test)]
mod tests;

use thiserror::Error;

pub use address::new_message_id;
pub use message::{Built, Outgoing, build_mail};
pub use parts::OutgoingFile;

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
