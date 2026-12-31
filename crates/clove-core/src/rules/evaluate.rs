//! What the rules of an address do with one mail. Nothing here reads or writes anything.

use super::{Addressed, Compare, Condition, Deed, Matching, Part, Rule, RuleId};
use crate::mail::{Action, Envelope, FolderId, Mailbox};

/// What is known about a mail when the rules look at it.
#[derive(Clone, Copy)]
pub struct Facts<'a> {
    /// What the mail says about itself.
    pub envelope: &'a Envelope,
    /// Its text. Only needed where a condition [`Condition::needs_content`].
    pub text: &'a str,
    /// Whether files came with it, needed alike.
    pub has_attachments: bool,
    /// The addresses of the user.
    pub mine: &'a [String],
    /// Whether the user has written to the sender.
    pub known_sender: bool,
}

fn fits(value: &str, compare: Compare, found: &str) -> bool {
    let found = found.trim().to_lowercase();
    match compare {
        Compare::Contains => found.contains(value),
        Compare::Is => found == value,
        Compare::EndsWith => found.ends_with(value),
    }
}

fn words(facts: &Facts<'_>, part: Part, compare: Compare, value: &str) -> bool {
    let value = value.trim().to_lowercase();
    if value.is_empty() {
        return false;
    }
    let found = |text: &str| fits(&value, compare, text);
    let named = |one: &Mailbox| found(one.name()) || found(one.address());
    let envelope = facts.envelope;
    match part {
        Part::Sender => named(&envelope.from),
        Part::Recipient => envelope.to.iter().chain(&envelope.cc).any(named),
        Part::Subject => found(&envelope.subject),
        Part::Text => found(facts.text),
    }
}

fn addressed(facts: &Facts<'_>, how: Addressed) -> bool {
    let envelope = facts.envelope;
    let mut all = envelope.to.iter().chain(&envelope.cc);
    let (first, second) = (all.next(), all.next());
    match how {
        Addressed::AmongMany => second.is_some(),
        Addressed::OnlyMe => {
            let mine = |one: &Mailbox| {
                let mut mine = facts.mine.iter();
                mine.any(|my| my.eq_ignore_ascii_case(one.address()))
            };
            second.is_none() && first.is_some_and(mine)
        }
    }
}

fn holds(condition: &Condition, facts: &Facts<'_>) -> bool {
    match condition {
        Condition::Words {
            part,
            compare,
            value,
        } => words(facts, *part, *compare, value),
        Condition::List(list) => {
            let found = facts.envelope.list.as_deref();
            found.is_some_and(|found| found.eq_ignore_ascii_case(list.trim()))
        }
        Condition::HasAttachment => facts.has_attachments,
        Condition::LargerThan(bytes) => u64::from(facts.envelope.size) > *bytes,
        Condition::Addressed(how) => addressed(facts, *how),
        Condition::KnownSender => facts.known_sender,
    }
}

pub(super) fn matches(rule: &Rule, facts: &Facts<'_>) -> bool {
    let definition = &rule.definition;
    let mut conditions = definition.conditions.iter();
    match definition.matching {
        Matching::All => {
            !definition.conditions.is_empty() && conditions.all(|one| holds(one, facts))
        }
        Matching::Any => conditions.any(|one| holds(one, facts)),
    }
}

/// What `rules`, in their order, do with a mail. `folders` are those of the address that can
/// take mails. The first move wins, and it comes last, after the marks, which would otherwise
/// have nothing to mark.
#[must_use]
pub fn evaluate(rules: &[Rule], facts: &Facts<'_>, folders: &[FolderId]) -> Vec<(RuleId, Action)> {
    let mut marks: Vec<(RuleId, Action)> = Vec::new();
    let mut moved = None;
    let running = rules
        .iter()
        .filter(|rule| rule.enabled && !rule.is_broken(folders));
    for rule in running.filter(|rule| matches(rule, facts)) {
        for deed in &rule.definition.deeds {
            let action = match *deed {
                Deed::MoveTo(folder) => Action::MoveTo(folder),
                Deed::Trash => Action::Trash,
                Deed::TrashFor(days) => Action::TrashFor(days),
                Deed::MarkRead => Action::SetSeen(true),
                Deed::Star => Action::Star,
                Deed::Important => Action::SetImportant(true),
                Deed::NotImportant => Action::SetImportant(false),
                Deed::Stop => continue,
            };
            if action.moves() {
                moved.get_or_insert((rule.id, action));
            } else if marks.iter().all(|&(_, known)| !known.settles(action)) {
                marks.push((rule.id, action));
            }
        }
        if rule.definition.deeds.contains(&Deed::Stop) {
            break;
        }
    }
    marks.extend(moved);
    marks
}

#[cfg(test)]
#[path = "evaluate_tests.rs"]
mod tests;
