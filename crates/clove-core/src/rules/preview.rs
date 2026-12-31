//! What a rule that is being written would do with the mails that are there.

use super::{Deed, Facts, Rule, evaluate, evaluate::matches};
use crate::mail::{Action, FolderId};

/// What a rule would do with one mail it fits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tried {
    /// What is left for it to do, the move last.
    pub actions: Vec<Action>,
    /// A rule above already moves the mail, or stops it, where this one would move it.
    pub taken: bool,
}

/// What `rule` does with a mail behind the rules `above` it, `None` if it does not fit.
/// Whether the rule is switched on does not matter here: it is tried out before that.
#[must_use]
pub fn try_rule(
    above: &[Rule],
    rule: &Rule,
    facts: &Facts<'_>,
    folders: &[FolderId],
) -> Option<Tried> {
    if rule.is_broken(folders) || !matches(rule, facts) {
        return None;
    }
    let stopped = above.iter().any(|one| {
        one.enabled
            && !one.is_broken(folders)
            && one.definition.deeds.contains(&Deed::Stop)
            && matches(one, facts)
    });
    let moved = evaluate(above, facts, folders)
        .iter()
        .any(|(_, action)| action.moves());
    let own = Rule {
        enabled: true,
        ..rule.clone()
    };
    let own = evaluate(std::slice::from_ref(&own), facts, folders);
    let wants_move = own.iter().any(|(_, action)| action.moves());
    let actions = own.into_iter().map(|(_, action)| action);
    let actions = actions.filter(|action| !(stopped || moved && action.moves()));
    Some(Tried {
        actions: actions.collect(),
        taken: wants_move && (moved || stopped),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mail::{Envelope, Mailbox},
        rules::{Compare, Condition, Matching, Part, RuleDefinition, RuleId},
    };

    const BILLS: FolderId = FolderId(2);
    const SHOP: FolderId = FolderId(3);

    fn rule(id: i64, word: &str, deeds: Vec<Deed>) -> Rule {
        Rule {
            id: RuleId(id),
            account: crate::mail::AccountId(1),
            enabled: true,
            definition: RuleDefinition {
                matching: Matching::All,
                conditions: vec![Condition::Words {
                    part: Part::Subject,
                    compare: Compare::Contains,
                    value: word.to_owned(),
                }],
                deeds,
                folder: None,
            },
        }
    }

    fn tried(above: &[Rule], rule: &Rule) -> Option<Tried> {
        let envelope = Envelope {
            from: Mailbox::new("", "a@b.example"),
            subject: "Rechnung vom Laden".to_owned(),
            ..Envelope::default()
        };
        let facts = Facts {
            envelope: &envelope,
            text: "",
            has_attachments: false,
            mine: &[],
            known_sender: false,
        };
        try_rule(above, rule, &facts, &[BILLS, SHOP])
    }

    #[test]
    fn an_earlier_move_takes_the_mail_but_leaves_the_marks() {
        let above = [rule(1, "Laden", vec![Deed::MoveTo(SHOP)])];
        let mut new = rule(2, "Rechnung", vec![Deed::MarkRead, Deed::MoveTo(BILLS)]);
        new.enabled = false;

        let found = tried(&above, &new).unwrap();

        assert_eq!(found.actions, [Action::SetSeen(true)]);
        assert!(found.taken);
        assert!(!tried(&[], &new).unwrap().taken);
    }

    #[test]
    fn a_stop_above_leaves_nothing_to_do() {
        let above = [rule(1, "Laden", vec![Deed::Stop])];
        let new = rule(2, "Rechnung", vec![Deed::Star, Deed::MoveTo(BILLS)]);

        let found = tried(&above, &new).unwrap();

        assert_eq!(found.actions, []);
        assert!(found.taken);
    }

    #[test]
    fn a_mail_that_does_not_fit_is_not_listed() {
        assert_eq!(tried(&[], &rule(1, "Reise", vec![Deed::Star])), None);
    }
}
