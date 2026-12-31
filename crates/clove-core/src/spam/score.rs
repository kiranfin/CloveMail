//! How much the clues of a mail look like spam. This is naive Bayes, with the single clues
//! joined by Fisher's method as Robinson proposed it: unlike the plain product it stays near
//! the middle when the clues are few or disagree, so that "0.9" means something.

use crate::mail::Checks;

/// So many mails of each kind are learned before the filter says anything.
pub const NEEDED: u32 = 30;
/// How strongly a word that was rarely seen is pulled to "says nothing".
const DOUBT: f64 = 0.45;
/// A word closer to one half than this says nothing.
const TELLING: f64 = 0.1;
/// Only the clearest words count.
const CLEAREST: usize = 150;
/// From here on a mail is marked, and from here on it may be moved.
const MARK: f64 = 0.9;
const MOVE: f64 = 0.99;

/// How many learned mails of each kind: all of them, or those with one word.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Said to be spam.
    pub spam: u32,
    /// Said not to be.
    pub good: u32,
}

/// What is done with a mail of a certain score. Missing a spam mail is better than losing a
/// good one, so both limits are high.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing happens.
    Good,
    /// It gets the spam mark.
    Mark,
    /// It gets the mark and is moved, where the user switched that on.
    Move,
}

impl Verdict {
    /// The verdict for a score of [`score`].
    #[must_use]
    pub fn of(score: f64) -> Self {
        if score >= MOVE {
            Self::Move
        } else if score >= MARK {
            Self::Mark
        } else {
            Self::Good
        }
    }
}

/// Mails of someone the user has written to are never spam, unless the sender is forged.
#[must_use]
pub fn never_spam(known_sender: bool, checks: Checks) -> bool {
    known_sender && checks != Checks::Forged
}

/// How likely spam a mail with this word is, between 0 and 1.
fn telling(all: Tally, word: Tally) -> f64 {
    let spam = f64::from(word.spam) / f64::from(all.spam);
    let good = f64::from(word.good) / f64::from(all.good);
    let seen = f64::from(word.spam) + f64::from(word.good);
    if seen == 0.0 {
        return 0.5;
    }
    let plain = spam / (spam + good);
    (DOUBT * 0.5 + seen * plain) / (DOUBT + seen)
}

/// The chance that a chi-squared value of `2 * pairs` degrees is at least `2 * half`.
fn chi_tail(half: f64, pairs: usize) -> f64 {
    let mut term = (-half).exp();
    let mut sum = term;
    let mut step = 0.0;
    for _ in 1..pairs {
        step += 1.0;
        term *= half / step;
        sum += term;
    }
    sum.min(1.0)
}

/// From 0, surely good, to 1, surely spam. `None` while `all` has learned too little.
#[must_use]
pub fn score(all: Tally, words: impl IntoIterator<Item = Tally>) -> Option<f64> {
    if all.spam < NEEDED || all.good < NEEDED {
        return None;
    }
    let distance = |p: &f64| (p - 0.5).abs();
    let words = words.into_iter().map(|word| telling(all, word));
    let mut clear: Vec<f64> = words.filter(|p| distance(p) > TELLING).collect();
    if clear.is_empty() {
        return Some(0.5);
    }
    clear.sort_by(|a, b| distance(b).total_cmp(&distance(a)).then(a.total_cmp(b)));
    clear.truncate(CLEAREST);
    let spammy = chi_tail(-clear.iter().map(|p| p.ln()).sum::<f64>(), clear.len());
    let good = chi_tail(
        -clear.iter().map(|p| (1.0 - p).ln()).sum::<f64>(),
        clear.len(),
    );
    Some((1.0 + spammy - good) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Tally = Tally { spam: 40, good: 80 };
    const SPAMMY: Tally = Tally { spam: 20, good: 0 };
    const HONEST: Tally = Tally { spam: 0, good: 30 };

    fn of(words: &[Tally]) -> f64 {
        score(ALL, words.iter().copied()).unwrap()
    }

    #[test]
    fn nothing_is_said_before_thirty_mails_of_each_kind() {
        for all in [(29, 100), (100, 29), (0, 0)] {
            let all = Tally {
                spam: all.0,
                good: all.1,
            };

            assert_eq!(score(all, [SPAMMY]), None);
        }
    }

    #[test]
    fn clues_of_one_kind_decide_and_mixed_ones_do_not() {
        assert_eq!(Verdict::of(of(&[SPAMMY; 10])), Verdict::Move);
        assert!(of(&[HONEST; 10]) < 0.01);
        let mixed = [[SPAMMY; 5], [HONEST; 5]].concat();
        assert_eq!(Verdict::of(of(&mixed)), Verdict::Good);
    }

    #[test]
    fn a_word_that_both_kinds_have_alike_or_nobody_saw_says_nothing() {
        let alike = Tally { spam: 10, good: 20 };

        assert!((of(&[alike, Tally::default()]) - 0.5).abs() < 1e-9);
        assert!((of(&[]) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn a_word_seen_once_does_not_get_a_mail_marked() {
        let once = Tally { spam: 1, good: 0 };

        assert_eq!(Verdict::of(of(&[once])), Verdict::Good);
    }

    #[test]
    fn very_many_clues_still_give_a_score_between_the_ends() {
        let many = vec![SPAMMY; 5000];

        let score = of(&many);

        assert!((0.99..=1.0).contains(&score), "{score}");
    }

    #[test]
    fn the_limits_are_those_of_the_plan() {
        assert_eq!(Verdict::of(0.899), Verdict::Good);
        assert_eq!(Verdict::of(0.9), Verdict::Mark);
        assert_eq!(Verdict::of(0.99), Verdict::Move);
    }

    #[test]
    fn a_known_sender_is_never_spam_unless_forged() {
        assert!(never_spam(true, Checks::Failed));
        assert!(!never_spam(true, Checks::Forged));
        assert!(!never_spam(false, Checks::Fine));
    }
}
