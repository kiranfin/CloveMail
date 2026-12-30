//! Addresses and ids as mail headers and SMTP take them.

use std::hash::{BuildHasher, RandomState};

use clove_core::mail::{Mailbox, clean_name};
use lettre::{Address, message::Mailbox as Named};

use super::BuildError;

/// The address with its domain in ASCII, so that umlauts in a domain work everywhere.
/// Umlauts before the `@` stay: they need a server that supports them.
pub(super) fn wire_address(address: &str) -> Result<Address, BuildError> {
    let (local, domain) = address.rsplit_once('@').ok_or(BuildError::Address)?;
    let domain = idna::domain_to_ascii(domain).map_err(|_| BuildError::Address)?;
    Address::new(local, domain).map_err(|_| BuildError::Address)
}

/// An address with the name it is shown with, which is cleaned once more: line breaks
/// must never reach a header.
pub(super) fn named(name: &str, address: &str) -> Result<Named, BuildError> {
    let name = Some(clean_name(name)).filter(|name| !name.is_empty());
    Ok(Named::new(name, wire_address(address)?))
}

pub(super) fn all_named(mailboxes: &[Mailbox]) -> Result<Vec<Named>, BuildError> {
    mailboxes
        .iter()
        .map(|mailbox| named(mailbox.name(), mailbox.address()))
        .collect()
}

/// A random number without another dependency: every `RandomState` has keys of its own.
fn random() -> u64 {
    RandomState::new().hash_one(0_u8)
}

/// A new `Message-ID` with the domain of the sender, never with the name of this PC.
///
/// # Errors
///
/// If the sender address cannot be used.
pub fn new_message_id(from: &str) -> Result<String, BuildError> {
    let address = wire_address(from)?;
    Ok(format!(
        "<{:016x}{:016x}@{}>",
        random(),
        random(),
        address.domain()
    ))
}
