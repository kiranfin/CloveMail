//! Which of the sentences are shown: the strongest, without saying a thing twice.

use super::{
    Sentence,
    facts::{Facts, facts},
    read::Candidate,
    signs::{Sign, signs},
    words::{Word, has, words},
};

/// From this many points a sentence is worth showing.
const ENOUGH: i32 = 30;
/// More would no longer be a glance.
const MOST: usize = 3;
/// Words of a newsletter that speak of what the reader pays or agreed to.
const CONTRACT: &[&str] = &[
    "preis*|*preis",
    "price|plan|subscription|contract|terms|fee",
    "vertrag*|*vertrag",
    "tarif*|*tarif",
    "*bedingungen",
    "beitrag*|*beitrag",
    "abo|abonnement",
    "miete|gebühr*",
    "konto*|*konto|account",
    "entgelt*|*entgelt",
];
/// Words that lead to the new value of a change, so that the next sentence is not needed.
const NEW_VALUE: &[&str] = &["auf|to|statt|instead"];

/// A sentence with what was found in it.
struct Weighed<'a> {
    candidate: &'a Candidate,
    words: Vec<Word>,
    facts: Facts,
    signs: Vec<Sign>,
}

impl Weighed<'_> {
    fn points(&self) -> i32 {
        self.signs.iter().map(|sign| sign.points()).sum()
    }

    fn shows(&self, sign: Sign) -> bool {
        self.signs.contains(&sign)
    }

    /// Whether `stronger` already says everything this one would.
    fn repeats(&self, stronger: &Self) -> bool {
        let mut own = self.signs.iter().filter(|sign| sign.concerns_the_reader());
        self.facts.within(&stronger.facts) && own.all(|sign| stronger.shows(*sign))
    }

    /// A change that does not say what holds now.
    fn leaves_open(&self) -> bool {
        self.shows(Sign::Change) && !(self.facts.any() && has(&self.words, NEW_VALUE))
    }

    fn changes_a_contract(&self) -> bool {
        self.shows(Sign::Change) && self.facts.any() && has(&self.words, CONTRACT)
    }
}

fn weigh(candidate: &Candidate) -> Weighed<'_> {
    let words = words(&candidate.text);
    let facts = facts(&words);
    let signs = signs(&candidate.text, &words, &facts);
    Weighed {
        candidate,
        words,
        facts,
        signs,
    }
}

/// The places of the sentences to show, the strongest taken first.
fn places(all: &[Weighed<'_>], newsletter: bool) -> Vec<usize> {
    // Otherwise every discount with a day would look important.
    if newsletter && !all.iter().any(Weighed::changes_a_contract) {
        return Vec::new();
    }
    let counts =
        |one: &Weighed<'_>| !newsletter || one.changes_a_contract() || one.shows(Sign::Right);
    let mut strong: Vec<usize> = (0..all.len())
        .filter(|&at| all[at].points() >= ENOUGH && counts(&all[at]))
        .collect();
    // The sort keeps the order of the mail among equals.
    strong.sort_by_key(|&at| -all[at].points());
    let mut chosen: Vec<usize> = Vec::new();
    for at in strong {
        let said = chosen.iter().any(|&other| all[at].repeats(&all[other]));
        if chosen.len() >= MOST || chosen.contains(&at) || said {
            continue;
        }
        chosen.push(at);
        let next = all.get(at + 1).filter(|next| next.facts.any());
        let needed = all[at].leaves_open() && next.is_some() && chosen.len() < MOST;
        if needed && !chosen.contains(&(at + 1)) {
            chosen.push(at + 1);
        }
    }
    chosen.sort_unstable();
    chosen
}

pub(super) fn choose(candidates: &[Candidate], newsletter: bool) -> Vec<Sentence> {
    let all: Vec<Weighed<'_>> = candidates.iter().map(weigh).collect();
    let shown = places(&all, newsletter).into_iter().map(|at| Sentence {
        paragraph: all[at].candidate.paragraph,
        range: all[at].candidate.range.clone(),
        text: all[at].candidate.text.clone(),
        points: all[at].points(),
    });
    shown.collect()
}
