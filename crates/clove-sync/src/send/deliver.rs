//! Hands one finished mail to a server and says what became of it. The one thing that has
//! to be right: whether the server may have the mail when the line breaks.

use std::{iter, time::Duration};

use clove_core::{
    compose::{Event, Failure},
    mail::{AccountSettings, Server},
};
use lettre::{
    Address,
    transport::smtp::{
        client::AsyncSmtpConnection,
        commands::{Data, Ehlo, Mail, Rcpt},
        extension::{Extension, MailBodyParameter, MailParameter},
        response::{Response, Severity},
    },
};
use tokio::time;

use super::smtp::{self, connect};
use crate::{ConnectError, Connector, Proof};

/// How much of the text goes out in one write.
const CHUNK: usize = 64 * 1024;

/// The slowest line that is still waited for, in bytes per second.
const SLOWEST: usize = 20_000;

/// The code of a server that finds a mail too large.
const TOO_LARGE: u16 = 552;

/// A mail ready to be handed over.
pub(super) struct Parcel<'a> {
    pub(super) from: Address,
    pub(super) recipients: Vec<Address>,
    pub(super) bytes: &'a [u8],
}

/// What became of a try.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Delivery {
    pub(super) event: Event,
    /// Recipients the server would not take.
    pub(super) refused: Vec<String>,
    /// The most bytes the server said it takes, zero for no limit. `None` if it was not
    /// asked.
    pub(super) limit: Option<u64>,
}

impl From<Event> for Delivery {
    fn from(event: Event) -> Self {
        Self {
            event,
            refused: Vec::new(),
            limit: None,
        }
    }
}

/// Tries once to send `parcel` through `server`.
///
/// # Errors
///
/// Why there was no login, in which case nothing of the mail went out.
pub(super) async fn deliver(
    connector: &Connector,
    account: &AccountSettings,
    server: &Server,
    proof: &Proof,
    parcel: &Parcel<'_>,
) -> Result<Delivery, ConnectError> {
    let mut line = connect(connector, account, server, proof)
        .await
        .inspect_err(|error| tracing::info!(%error, "no connection for sending"))?;
    let patience = connector.patience();
    let delivery = hand_over(&mut line, patience, parcel).await;
    // What the server says to the goodbye changes nothing any more.
    if time::timeout(patience, line.quit()).await.is_err() {
        tracing::info!("no goodbye from the server");
    }
    Ok(delivery)
}

/// What to make of a try that never got to the mail.
pub(super) fn not_connected(error: ConnectError) -> Event {
    let why = match error {
        ConnectError::Unreachable(_)
        | ConnectError::Timeout
        | ConnectError::Lost
        | ConnectError::Refused
        | ConnectError::Full => return Event::NotTaken,
        ConnectError::Rejected | ConnectError::Expired => Failure::Login,
        ConnectError::Certificate | ConnectError::Tls | ConnectError::NoStartTls => {
            Failure::Insecure
        }
        ConnectError::Settings(_) => Failure::Settings,
    };
    Event::Refused(why)
}

/// Sender, recipients, then the text. Until the text is out, nothing can have arrived.
async fn hand_over(
    line: &mut AsyncSmtpConnection,
    patience: Duration,
    parcel: &Parcel<'_>,
) -> Delivery {
    let mut limit = None;
    let announced = announce(line, patience, parcel, &mut limit).await;
    let mut delivery = match announced {
        Ok(()) => to_each(line, patience, parcel).await,
        Err(event) => event.into(),
    };
    delivery.limit = limit;
    delivery
}

/// The recipients, then the text.
async fn to_each(
    line: &mut AsyncSmtpConnection,
    patience: Duration,
    parcel: &Parcel<'_>,
) -> Delivery {
    let (refused, none) = match recipients(line, patience, &parcel.recipients).await {
        Ok(answers) => answers,
        Err(event) => return event.into(),
    };
    let event = match none {
        Some(event) => event,
        None => text(line, patience, parcel.bytes).await,
    };
    Delivery {
        event,
        refused,
        limit: None,
    }
}

/// `MAIL FROM`, after looking whether the server can carry this mail at all.
async fn announce(
    line: &mut AsyncSmtpConnection,
    patience: Duration,
    parcel: &Parcel<'_>,
    limit: &mut Option<u64>,
) -> Result<(), Event> {
    // lettre does not tell the size limit, so the greeting is asked for once more.
    let greeting = command(line, patience, Ehlo::new(smtp::hello())).await?;
    let takes = size_limit(&greeting);
    *limit = Some(takes.unwrap_or(0));
    if takes.is_some_and(|takes| parcel.bytes.len() as u64 > takes) {
        return Err(Event::Refused(Failure::TooLarge));
    }
    let knows = |what| line.server_info().supports_feature(what);
    let mut options = Vec::new();
    let mut addresses = iter::once(&parcel.from).chain(&parcel.recipients);
    if !addresses.all(|address| AsRef::<str>::as_ref(address).is_ascii()) {
        if !knows(Extension::SmtpUtfEight) {
            return Err(Event::Refused(Failure::Address));
        }
        options.push(MailParameter::SmtpUtfEight);
    }
    if !parcel.bytes.is_ascii() && knows(Extension::EightBitMime) {
        options.push(MailParameter::Body(MailBodyParameter::EightBitMime));
    }
    let mail = Mail::new(Some(parcel.from.clone()), options);
    command(line, patience, mail).await.map(drop)
}

/// The size a server takes at most. Zero stands for no fixed limit.
fn size_limit(greeting: &Response) -> Option<u64> {
    let limit = greeting.message().find_map(|feature| {
        let (name, value) = feature.split_once(' ')?;
        name.eq_ignore_ascii_case("SIZE")
            .then(|| value.trim().parse().ok())?
    });
    limit.filter(|&limit| limit > 0)
}

/// Names every recipient. Returns those the server would not take, and what to make of
/// it if it took none.
async fn recipients(
    line: &mut AsyncSmtpConnection,
    patience: Duration,
    all: &[Address],
) -> Result<(Vec<String>, Option<Event>), Event> {
    let mut refused = Vec::new();
    let mut for_good = false;
    for address in all {
        let asked = line.command(Rcpt::new(address.clone(), Vec::new()));
        match time::timeout(patience, asked).await {
            Ok(Ok(_)) => {}
            Ok(Err(error)) if error.status().is_some() => {
                for_good |= error.is_permanent();
                refused.push(address.to_string());
            }
            _ => return Err(Event::NotTaken),
        }
    }
    let why = if for_good {
        Event::Refused(Failure::Recipients)
    } else {
        Event::NotTaken
    };
    let none = (refused.len() == all.len()).then_some(why);
    Ok((refused, none))
}

/// A command before the text, so a broken line means that nothing went out.
async fn command(
    line: &mut AsyncSmtpConnection,
    patience: Duration,
    command: impl std::fmt::Display,
) -> Result<Response, Event> {
    match time::timeout(patience, line.command(command)).await {
        Ok(Ok(response)) => Ok(response),
        Ok(Err(error)) => Err(rejected(&error).unwrap_or(Event::NotTaken)),
        Err(_) => Err(Event::NotTaken),
    }
}

/// What a no of the server means, `None` if the error is no answer of it.
fn rejected(error: &lettre::transport::smtp::Error) -> Option<Event> {
    let code = u16::from(error.status()?);
    Some(match code {
        TOO_LARGE => Event::Refused(Failure::TooLarge),
        _ if error.is_permanent() => Event::Refused(Failure::Refused),
        _ => Event::NotTaken,
    })
}

/// `DATA` and the text. The server takes a mail only with the line that ends it, so a
/// line that breaks before that was written has not delivered anything.
async fn text(line: &mut AsyncSmtpConnection, patience: Duration, bytes: &[u8]) -> Event {
    let ready = match command(line, patience, Data).await {
        Ok(ready) => ready,
        Err(event) => return event,
    };
    if ready.code().severity != Severity::PositiveIntermediate {
        return Event::NotTaken;
    }
    let mut ending = false;
    // Asked for one more piece than there is: the end of the text is written next.
    let pieces = bytes.chunks(CHUNK).chain(iter::from_fn(|| {
        ending = true;
        None
    }));
    let slow = Duration::from_secs(u64::try_from(bytes.len() / SLOWEST).unwrap_or(u64::MAX));
    let limit = (patience * 4).saturating_add(slow);
    let answer = time::timeout(limit, line.message_iter(pieces)).await;
    match answer {
        Ok(Ok(reply)) if reply.code().severity == Severity::PositiveCompletion => Event::Accepted,
        Ok(Err(error)) => rejected(&error).unwrap_or_else(|| unanswered(ending)),
        _ => unanswered(ending),
    }
}

const fn unanswered(ending: bool) -> Event {
    if ending {
        Event::NoAnswer
    } else {
        Event::NotTaken
    }
}
