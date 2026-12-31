//! What is looked at in a mail: its words, the domain of its sender and a few things about how
//! it is built.

use std::{borrow::Cow, collections::BTreeSet, fmt};

use crate::{
    mail::{Body, Checks, Envelope},
    mail_html::{self, Document},
};

/// How much of the text of one mail is read, in characters, and how many clues are taken.
/// Both bound the work and the database for a mail made to be huge.
const TEXT: usize = 100_000;
const MOST: usize = 2000;
/// Shorter words say nothing, longer ones are codes that never come again.
const LENGTHS: std::ops::RangeInclusive<usize> = 3..=20;
/// From this many links on a mail has many of them.
const MANY_LINKS: usize = 10;
/// A mail with one picture and fewer letters than this is only that picture.
const FEW_LETTERS: usize = 40;

// Marks of the clues that are no words of the text. A word holds no colon.
const SUBJECT: &str = "subject:";
const SENDER: &str = "from:";
const MANY: &str = "links:many";
const SOME: &str = "links:some";
const MISLEADING: &str = "links:misleading";
const ONE_PICTURE: &str = "picture:alone";
const FAILED: &str = "checks:failed";

/// The clues of one mail, each once.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Clues(BTreeSet<String>);

impl fmt::Debug for Clues {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Clues({})", self.0.len())
    }
}

fn words(text: &str) -> impl Iterator<Item = String> {
    let all = text.split(|c: char| !c.is_alphanumeric());
    all.filter(|word| LENGTHS.contains(&word.chars().count()))
        .filter(|word| !word.chars().all(char::is_numeric))
        .map(str::to_lowercase)
}

/// The host of a web address, or of words that look like one, without a leading `www.`.
fn host(address: &str) -> Option<String> {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next()?;
    // What stands before an `@` is a name to sign in with, a favourite way to mislead.
    let host = host.rsplit('@').next()?.split(':').next()?.to_lowercase();
    let host = host
        .strip_prefix("www.")
        .unwrap_or(&host)
        .trim_end_matches('.');
    let (_, ending) = host.rsplit_once('.')?;
    let fits = |c: char| c.is_alphanumeric() || c == '.' || c == '-';
    let is_host = ending.chars().count() > 1
        && ending.chars().all(char::is_alphabetic)
        && host.chars().all(fits);
    is_host.then(|| host.to_owned())
}

/// Whether one host belongs to the other, as `shop.example.org` does to `example.org`.
fn related(a: &str, b: &str) -> bool {
    let below = |a: &str, b: &str| a.strip_suffix(b).is_some_and(|rest| rest.ends_with('.'));
    a == b || below(a, b) || below(b, a)
}

/// Whether the words of a link name another place than the one it leads to.
fn misleads(link: &str, shown: &str) -> bool {
    let shown = shown.trim();
    // Only words that are clearly an address, not a sentence or a file name.
    let written = shown.starts_with("http") || shown.starts_with("www.");
    let bare = !shown.contains(char::is_whitespace) && shown.contains('.') && !shown.contains('@');
    if !(written || bare) || link.starts_with("mailto:") {
        return false;
    }
    match (host(shown), host(link)) {
        (Some(shown), Some(link)) => !related(&shown, &link),
        _ => false,
    }
}

impl Clues {
    /// The clues of a mail. Without its content only the header speaks.
    #[must_use]
    pub fn of(envelope: &Envelope, body: Option<&Body>) -> Self {
        let mut clues = Self::default();
        let subject = words(&envelope.subject).map(|word| format!("{SUBJECT}{word}"));
        clues.take(subject);
        let domain = envelope.from.address().rsplit_once('@');
        if let Some(domain) = domain.and_then(|(_, domain)| host(domain)) {
            clues.take([format!("{SENDER}{domain}")]);
        }
        if envelope.checks != Checks::Fine {
            clues.take([FAILED.to_owned()]);
        }
        if let Some(body) = body {
            clues.take_content(body);
        }
        clues
    }

    fn take(&mut self, clues: impl IntoIterator<Item = String>) {
        for clue in clues {
            if self.0.len() >= MOST {
                return;
            }
            self.0.insert(clue);
        }
    }

    fn take_content(&mut self, body: &Body) {
        let document = body.html.as_deref().map(mail_html::parse);
        if let Some(document) = &document {
            self.take_build(document);
        }
        let text = match (&body.text, &document) {
            (Some(text), _) => Cow::Borrowed(text.as_str()),
            (None, Some(document)) => Cow::Owned(document.text()),
            (None, None) => Cow::Borrowed(""),
        };
        if document.is_none() {
            self.take_links(text.matches("http://").count() + text.matches("https://").count());
        }
        let end = text
            .char_indices()
            .nth(TEXT)
            .map_or(text.len(), |(at, _)| at);
        self.take(words(&text[..end]));
    }

    fn take_links(&mut self, count: usize) {
        if count >= MANY_LINKS {
            self.take([MANY.to_owned()]);
        } else if count > 0 {
            self.take([SOME.to_owned()]);
        }
    }

    /// The things about how the HTML is built.
    fn take_build(&mut self, document: &Document) {
        let links = document.links();
        self.take_links(links.len());
        if links.iter().any(|(link, shown)| misleads(link, shown)) {
            self.take([MISLEADING.to_owned()]);
        }
        let paragraphs = document.paragraphs();
        let letters: usize = paragraphs
            .iter()
            .map(|p| p.text().trim().chars().count())
            .sum();
        if document.picture_count() == 1 && letters < FEW_LETTERS {
            self.take([ONE_PICTURE.to_owned()]);
        }
    }

    /// Each clue, in a fixed order.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }

    /// As it is kept in the database. No clue holds a line break.
    #[must_use]
    pub fn to_lines(&self) -> String {
        self.iter().collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
#[path = "clues_tests.rs"]
mod tests;
