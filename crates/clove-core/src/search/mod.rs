//! What the user types into the search, read into words and filters. It is never passed on as
//! the syntax of the full text index: every word is quoted. What was searched for is neither
//! saved nor logged, so nothing here writes it out when it is debug printed.

mod day;
mod fold;
mod folder;
mod parse;

use std::fmt;

pub use day::Day;
pub use fold::{At, occurrences};
pub use folder::folder_matches;

/// Where in a mail a word has to stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// Anywhere: names, addresses, subject, file names or text.
    Anywhere,
    /// In the name or address of the sender.
    Sender,
    /// In the names or addresses it was sent to.
    Recipients,
    /// In the subject.
    Subject,
}

/// One word, or several in quotes that have to follow each other. The last one may be the
/// beginning of a longer word.
#[derive(Clone, PartialEq, Eq)]
pub struct Term {
    /// Where it has to stand.
    pub field: Field,
    /// What was typed, without the quotes.
    pub text: String,
}

/// One filter that stands beside the typed words.
#[derive(Clone, PartialEq, Eq)]
pub enum Chip {
    /// A word of the sender.
    Sender(String),
    /// A word of the recipients.
    Recipients(String),
    /// A word of the subject.
    Subject(String),
    /// With files.
    Attachment,
    /// Not read yet.
    Unread,
    /// Folders whose name begins like this.
    Folder(String),
    /// Received on this day or later.
    After(Day),
    /// Received before this day.
    Before(Day),
}

impl fmt::Debug for Chip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Chip")
    }
}

/// A search: every part of it has to fit.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct SearchQuery {
    /// The words.
    pub terms: Vec<Term>,
    /// Only mails with files.
    pub attachment: bool,
    /// Only unread mails.
    pub unread: bool,
    /// Received on this day or later.
    pub from_day: Option<Day>,
    /// Received before this day.
    pub before_day: Option<Day>,
    /// Only folders whose name begins like this, see [`folder_matches`].
    pub folder: Option<String>,
}

impl SearchQuery {
    /// Reads what was typed. Filters are written `von:anna`, `betreff:"neue rechnung"`,
    /// `hat:anhang`, `ist:ungelesen`, `ordner:reisen`, `nach:2026-01` and `vor:2026-03`, or
    /// with their English names. What looks like a filter but is none is searched as words.
    #[must_use]
    pub fn parse(typed: &str) -> Self {
        parse::query(typed)
    }

    /// Reads what was typed beside these filters.
    #[must_use]
    pub fn with_chips(typed: &str, chips: &[Chip]) -> Self {
        let mut query = Self::parse(typed);
        for chip in chips {
            parse::add(&mut query, chip);
        }
        query
    }

    /// Takes the filters that are typed to the end out of `typed`, so that they can be
    /// shown as chips. Returns them and what is left.
    #[must_use]
    pub fn take_chips(typed: &str) -> (Vec<Chip>, String) {
        parse::take_chips(typed)
    }

    /// Whether it asks for nothing, so that there is nothing to show.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The words as the full text index takes them, `None` if there are none. Its columns
    /// are `sender`, `recipients`, `subject`, `attachments` and `body`.
    #[must_use]
    pub fn match_expression(&self) -> Option<String> {
        let phrases: Vec<String> = self.terms.iter().map(phrase).collect();
        (!phrases.is_empty()).then(|| phrases.join(" AND "))
    }
}

/// One term as a quoted prefix phrase. Inside the quotes only a quote means anything, and it
/// is written twice.
fn phrase(term: &Term) -> String {
    let column = match term.field {
        Field::Anywhere => "",
        Field::Sender => "sender : ",
        Field::Recipients => "recipients : ",
        Field::Subject => "subject : ",
    };
    format!("{column}\"{}\"*", term.text.replace('"', "\"\""))
}

impl fmt::Debug for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Term")
            .field("field", &self.field)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for SearchQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SearchQuery")
            .field("terms", &self.terms.len())
            .field("attachment", &self.attachment)
            .field("unread", &self.unread)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
