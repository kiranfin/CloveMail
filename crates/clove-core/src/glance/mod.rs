//! "At a glance": the sentences of a mail that matter most, chosen by fixed rules. Each one is
//! copied word for word, so nothing can be made up. All of it works on the document that the
//! reader draws, since the plain text part of a mail may say something else.

mod choose;
mod facts;
mod patterns;
mod read;
mod signs;
mod words;

use std::{cmp::Reverse, ops::Range};

use crate::{
    mail::{Checks, Envelope},
    mail_html::Document,
};

/// From this many words on a mail gets sentences. A shorter one is read just as fast.
const LONG_ENOUGH: usize = 70;

/// What the app knows about a mail besides its text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "each is a fact of its own")]
pub struct Situation {
    /// It came through a mailing list or offers to unsubscribe.
    pub newsletter: bool,
    /// It lies in the spam folder or is marked as spam.
    pub spam: bool,
    /// Its sender is forged.
    pub forged: bool,
    /// It brings a code to sign in, which has a line of its own.
    pub code: bool,
}

impl Situation {
    /// What the header of a mail says. Spam and codes are known elsewhere.
    #[must_use]
    pub fn of(envelope: &Envelope) -> Self {
        Self {
            newsletter: envelope.list.is_some() || envelope.bulk,
            forged: envelope.checks == Checks::Forged,
            ..Self::default()
        }
    }
}

/// One sentence to show above a mail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sentence {
    /// Which of [`Document::paragraphs`] it stands in.
    pub paragraph: usize,
    /// Its bytes in the text of that paragraph, so that the reader can jump there.
    pub range: Range<usize>,
    /// Its words as they may be drawn, wrapped lines joined.
    pub text: String,
    /// How strong its signs are, so that one place can show only the strongest.
    pub points: i32,
}

/// At most three sentences of the mail, in its order. None is a fine answer: a box that
/// speaks for the app must never be filled with something weak.
#[must_use]
pub fn glance(document: &Document, situation: Situation) -> Vec<Sentence> {
    // A sentence such as "your account will be locked" must not get that place.
    if situation.spam || situation.forged || situation.code {
        return Vec::new();
    }
    let text = read::read(document);
    if text.words < LONG_ENOUGH {
        return Vec::new();
    }
    choose::choose(&text.candidates, situation.newsletter)
}

/// The one sentence for a place with room for a single one, the earlier of equals.
#[must_use]
pub fn strongest(sentences: Vec<Sentence>) -> Option<Sentence> {
    sentences.into_iter().min_by_key(|one| Reverse(one.points))
}

#[cfg(test)]
mod choice_tests;
#[cfg(test)]
mod corpus_tests;
#[cfg(test)]
mod tests;
