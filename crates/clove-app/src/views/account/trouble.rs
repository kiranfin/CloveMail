//! What to say about a wrong input or a server that gave no login, and at which field.

use clove_core::mail::{AccountError, DraftError};
use clove_sync::ConnectError;

use super::Field;
use crate::strings::{self, Text};

/// Where a wrong input is, and what to say about it.
pub(super) fn draft_trouble(error: DraftError) -> (Option<Field>, Text) {
    match error {
        DraftError::Address(_) => (Some(Field::Address), strings::WRONG_ADDRESS),
        DraftError::MicrosoftLogin => (Some(Field::Address), strings::MICROSOFT_DETAIL),
        DraftError::Account(error) => account_trouble(error),
    }
}

fn account_trouble(error: AccountError) -> (Option<Field>, Text) {
    match error {
        AccountError::Host => (Some(Field::Host), strings::WRONG_HOST),
        AccountError::Port => (Some(Field::Port), strings::WRONG_PORT),
        AccountError::User => (Some(Field::User), strings::WRONG_USER),
    }
}

/// What to say when the server gave no login.
pub(super) fn connect_trouble(error: ConnectError) -> (Option<Field>, Text) {
    match error {
        ConnectError::Settings(error) => account_trouble(error),
        ConnectError::Rejected => (Some(Field::Password), connect_text(error)),
        _ => (None, connect_text(error)),
    }
}

/// The same for the server for sending, whose fields are others.
pub(super) fn sending_trouble(error: ConnectError) -> (Option<Field>, Text) {
    match connect_trouble(error) {
        (Some(Field::Host), text) => (Some(Field::SmtpHost), text),
        (Some(Field::Port), text) => (Some(Field::SmtpPort), text),
        (field, _) if error == ConnectError::Rejected => (field, strings::SEND_REJECTED),
        other => other,
    }
}

/// Why there is no login, in words.
pub(in crate::views) fn connect_text(error: ConnectError) -> Text {
    match error {
        ConnectError::Settings(error) => account_trouble(error).1,
        ConnectError::Unreachable(_) => strings::UNREACHABLE,
        ConnectError::Timeout => strings::TIMEOUT,
        ConnectError::Certificate => strings::CERTIFICATE,
        ConnectError::Tls | ConnectError::NoStartTls => strings::NO_ENCRYPTION,
        ConnectError::Refused => strings::REFUSED,
        ConnectError::Rejected => strings::REJECTED,
        ConnectError::Expired => strings::LOGIN_EXPIRED,
        ConnectError::Lost => strings::LOST,
        ConnectError::Full => strings::MAILBOX_FULL,
    }
}
