//! What a mail that can wait is about, so that the start page can count it in one group.

use crate::{
    importance::{is_no_reply, words},
    mail::Envelope,
};

/// Hosts that tell about shared work.
const SHARED_WORK: [&str; 14] = [
    "github.com",
    "gitlab.com",
    "bitbucket.org",
    "atlassian.net",
    "atlassian.com",
    "slack.com",
    "notion.so",
    "figma.com",
    "trello.com",
    "asana.com",
    "linear.app",
    "sharepointonline.com",
    "teams.mail.microsoft",
    "docs.google.com",
];
/// Words of a subject about something bought, as they begin in German.
const ORDER_STARTS: [&str; 7] = [
    "bestell",
    "liefer",
    "versand",
    "versendet",
    "sendung",
    "paket",
    "zahlung",
];
/// And whole words in English.
const ORDER_WORDS: [&str; 10] = [
    "order",
    "orders",
    "shipped",
    "shipment",
    "delivery",
    "delivered",
    "invoice",
    "receipt",
    "parcel",
    "payment",
];
/// Names before the `@` that no single person uses.
const NOT_A_PERSON: [&str; 10] = [
    "info",
    "news",
    "newsletter",
    "service",
    "support",
    "team",
    "kontakt",
    "contact",
    "hello",
    "notifications",
];

/// The group a mail is counted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Notices about shared documents, tickets and code.
    Collaboration,
    /// Written by a person.
    Personal,
    /// Orders, deliveries and invoices.
    Orders,
    /// Mailing lists and newsletters.
    Newsletters,
    /// Everything else.
    Other,
}

impl Kind {
    /// All kinds, in the order they are listed.
    pub const ALL: [Self; 5] = [
        Self::Collaboration,
        Self::Personal,
        Self::Orders,
        Self::Newsletters,
        Self::Other,
    ];
}

fn shares_work(address: &str) -> bool {
    let Some((local, host)) = address.split_once('@') else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    let mut known = SHARED_WORK.iter();
    let under = |known: &&str| {
        let rest = host.strip_suffix(*known);
        rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
    };
    // Google sends shared documents from its main domain.
    known.any(under) || (host == "google.com" && local.starts_with("drive-shares"))
}

fn about_an_order(subject: &str) -> bool {
    let subject = subject.to_lowercase();
    words(&subject).any(|word| {
        let starts = ORDER_STARTS.iter().any(|start| word.starts_with(start));
        // Invoices come as compounds such as "Stromrechnung"; a "Berechnung" is none.
        let bill = word.ends_with("rechnung") && !word.ends_with("berechnung");
        starts || bill || ORDER_WORDS.contains(&word)
    })
}

fn from_a_person(address: &str) -> bool {
    let local = address.split('@').next().unwrap_or_default();
    let local = local.to_ascii_lowercase();
    !is_no_reply(address) && !NOT_A_PERSON.contains(&local.as_str())
}

/// The kind of a mail. `bulk` says that it offers to unsubscribe.
#[must_use]
pub fn kind_of(envelope: &Envelope, bulk: bool) -> Kind {
    let address = envelope.from.address();
    if shares_work(address) {
        Kind::Collaboration
    // Shops send invoices with a way to unsubscribe, mailing lists send none.
    } else if envelope.list.is_none() && about_an_order(&envelope.subject) {
        Kind::Orders
    } else if envelope.list.is_some() || bulk {
        Kind::Newsletters
    } else if from_a_person(address) {
        Kind::Personal
    } else {
        Kind::Other
    }
}

#[cfg(test)]
mod tests;
