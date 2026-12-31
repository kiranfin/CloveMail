//! The one table of signs a sentence can show, and what they weigh.

use super::{
    facts::{Facts, names_a_deadline},
    patterns::{
        ACCEPTANCE, CHANGE, DUE, EVENT, NOT_NEEDED, ONLY_POLITE, PLEASANTRY, PRESSING, READY,
        REFUSAL, REQUEST, RIGHT, SUM, UNCHANGED,
    },
    words::{Word, has},
};
use crate::importance::asks_the_reader;

/// One sign a sentence shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    Refusal,
    Acceptance,
    Due,
    Change,
    Request,
    Deadline,
    Question,
    Amount,
    Day,
    Right,
    Ready,
    Sum,
    Event,
    Pressing,
    Time,
    Pleasantry,
    OnlyPolite,
}

impl Sign {
    pub(super) const fn points(self) -> i32 {
        match self {
            Self::Refusal | Self::Acceptance => 35,
            Self::Change | Self::Event | Self::Due => 25,
            Self::Request | Self::Deadline => 20,
            Self::Question
            | Self::Amount
            | Self::Day
            | Self::Right
            | Self::Ready
            | Self::Sum
            | Self::Pressing => 15,
            Self::Time => 5,
            Self::Pleasantry => -20,
            Self::OnlyPolite => -30,
        }
    }

    /// Whether it asks or tells the reader to do something, which a day or amount alone
    /// does not.
    pub(super) const fn concerns_the_reader(self) -> bool {
        matches!(
            self,
            Self::Refusal
                | Self::Acceptance
                | Self::Due
                | Self::Request
                | Self::Question
                | Self::Right
                | Self::Ready
        )
    }
}

/// The signs of one sentence, each at most once.
pub(super) fn signs(sentence: &str, words: &[Word], facts: &Facts) -> Vec<Sign> {
    let shown = [
        (Sign::Refusal, has(words, REFUSAL)),
        (Sign::Acceptance, has(words, ACCEPTANCE)),
        (Sign::Due, has(words, DUE)),
        (Sign::Change, has(words, CHANGE) && !has(words, UNCHANGED)),
        (Sign::Request, has(words, REQUEST)),
        (Sign::Deadline, names_a_deadline(words)),
        (Sign::Question, asks_the_reader(sentence)),
        (Sign::Amount, !facts.amounts.is_empty()),
        (Sign::Day, !facts.days.is_empty()),
        (Sign::Right, has(words, RIGHT)),
        (Sign::Ready, has(words, READY) && !has(words, NOT_NEEDED)),
        (Sign::Sum, has(words, SUM)),
        (Sign::Event, has(words, EVENT)),
        (Sign::Pressing, has(words, PRESSING)),
        (Sign::Time, facts.time),
        (Sign::Pleasantry, has(words, PLEASANTRY)),
        (Sign::OnlyPolite, has(words, ONLY_POLITE)),
    ];
    let found = shown.into_iter().filter(|(_, shows)| *shows);
    found.map(|(sign, _)| sign).collect()
}
