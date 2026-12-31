//! How the models are written into columns and read back.

use clove_core::{
    compose::{Failure, State},
    mail::{Action, AddressColor, AddressSymbol, Checks, FolderRole, Mailbox, Tls},
};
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

pub(crate) const fn checks_number(checks: Checks) -> u8 {
    match checks {
        Checks::Fine => 0,
        Checks::Failed => 1,
        Checks::Forged => 2,
    }
}

pub(crate) const fn checks_of(number: u8) -> Checks {
    match number {
        1 => Checks::Failed,
        2 => Checks::Forged,
        _ => Checks::Fine,
    }
}

pub(crate) const fn role_number(role: FolderRole) -> u8 {
    match role {
        FolderRole::Inbox => 0,
        FolderRole::Trash => 1,
        FolderRole::Archive => 2,
        FolderRole::Sent => 3,
        FolderRole::Drafts => 4,
        FolderRole::Spam => 5,
    }
}

pub(crate) fn role_of(number: u8) -> Option<FolderRole> {
    let all = [
        FolderRole::Inbox,
        FolderRole::Trash,
        FolderRole::Archive,
        FolderRole::Sent,
        FolderRole::Drafts,
        FolderRole::Spam,
    ];
    all.into_iter().find(|&role| role_number(role) == number)
}

pub(crate) const fn action_number(action: Action) -> u8 {
    match action {
        Action::SetSeen(false) => 0,
        Action::SetSeen(true) => 1,
        Action::Archive => 2,
        Action::Trash => 3,
        Action::MoveTo(_) => 4,
        Action::Star => 5,
        Action::SetImportant(true) => 6,
        Action::SetImportant(false) => 7,
        // Only in the log of the rules, with the days beside it.
        Action::TrashFor(_) => 8,
    }
}

pub(crate) fn action_of(number: u8) -> Option<Action> {
    let all = [
        Action::SetSeen(false),
        Action::SetSeen(true),
        Action::Archive,
        Action::Trash,
        Action::Star,
        Action::SetImportant(true),
        Action::SetImportant(false),
    ];
    all.into_iter()
        .find(|&action| action_number(action) == number)
}

const FAILURES: [Failure; 9] = [
    Failure::Refused,
    Failure::Recipients,
    Failure::Login,
    Failure::TooLarge,
    Failure::Address,
    Failure::Insecure,
    Failure::Settings,
    Failure::Unreachable,
    Failure::Permission,
];

pub(crate) fn failure_number(failure: Failure) -> u8 {
    let mut all = (0..).zip(FAILURES);
    all.find_map(|(number, known)| (known == failure).then_some(number))
        .unwrap_or_default()
}

pub(crate) const fn state_number(state: State) -> u8 {
    match state {
        State::Waiting { .. } => 0,
        State::Sending { .. } => 1,
        State::Sent => 2,
        State::Failed(_) => 3,
        State::Unknown => 4,
        State::Draft => 5,
    }
}

/// The state of an outbox row. An unknown one is an error: guessing could send a mail twice.
pub(crate) fn state_of(
    number: u8,
    due: i64,
    attempts: u32,
    failure: Option<u8>,
) -> rusqlite::Result<State> {
    let attempts = usize::try_from(attempts).unwrap_or(usize::MAX);
    let why = failure.and_then(|number| FAILURES.get(usize::from(number)));
    Ok(match (number, why) {
        (0, _) => State::Waiting { due, attempts },
        (1, _) => State::Sending { attempts },
        (2, _) => State::Sent,
        (3, Some(why)) => State::Failed(*why),
        (4, _) => State::Unknown,
        (5, _) => State::Draft,
        _ => return Err(unreadable(0)),
    })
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
