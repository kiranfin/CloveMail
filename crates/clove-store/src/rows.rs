//! How the models are written into columns and read back.

use clove_core::mail::{Action, AddressColor, AddressSymbol, FolderRole, Mailbox, Tls};
use rusqlite::types::Type;

/// A value that no version of the app has written.
pub(crate) fn unreadable(column: usize) -> rusqlite::Error {
    let error = Box::from("unknown value in the database");
    rusqlite::Error::FromSqlConversionFailure(column, Type::Integer, error)
}

pub(crate) fn color_number(color: AddressColor) -> u8 {
    let mut all = (0..).zip(AddressColor::ALL);
    all.find_map(|(number, known)| (known == color).then_some(number))
        .unwrap_or_default()
}

pub(crate) fn color_of(number: u8) -> AddressColor {
    let found = AddressColor::ALL.get(usize::from(number));
    found.copied().unwrap_or_default()
}

pub(crate) fn symbol_number(symbol: AddressSymbol) -> u8 {
    let mut all = (0..).zip(AddressSymbol::ALL);
    all.find_map(|(number, known)| (known == symbol).then_some(number))
        .unwrap_or_default()
}

pub(crate) fn symbol_of(number: u8) -> AddressSymbol {
    let found = AddressSymbol::ALL.get(usize::from(number));
    found.copied().unwrap_or_default()
}

pub(crate) const fn tls_number(tls: Tls) -> u8 {
    match tls {
        Tls::Direct => 0,
        Tls::StartTls => 1,
    }
}

pub(crate) fn tls_of(number: u8) -> Tls {
    // Both ways are secured, so an unknown one falls back to the stricter.
    if number == 1 {
        Tls::StartTls
    } else {
        Tls::Direct
    }
}

pub(crate) const fn role_number(role: FolderRole) -> u8 {
    match role {
        FolderRole::Inbox => 0,
        FolderRole::Trash => 1,
        FolderRole::Archive => 2,
    }
}

pub(crate) const fn action_number(action: Action) -> u8 {
    match action {
        Action::SetSeen(false) => 0,
        Action::SetSeen(true) => 1,
        Action::Archive => 2,
        Action::Trash => 3,
    }
}

pub(crate) fn action_of(number: u8) -> Option<Action> {
    let all = [
        Action::SetSeen(false),
        Action::SetSeen(true),
        Action::Archive,
        Action::Trash,
    ];
    all.get(usize::from(number)).copied()
}

/// One recipient per line, name and address apart by a tab. Cleaned names hold neither.
pub(crate) fn joined(mailboxes: &[Mailbox]) -> String {
    let lines: Vec<String> = mailboxes
        .iter()
        .map(|m| format!("{}\t{}", m.name(), m.address()))
        .collect();
    lines.join("\n")
}

pub(crate) fn split(column: &str) -> Vec<Mailbox> {
    column
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(name, address)| Mailbox::new(name, address))
        .collect()
}
