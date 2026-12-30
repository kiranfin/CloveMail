use super::*;
use crate::{mail::AccountId, rules::RuleDefinition};

const SHOPPING: FolderId = FolderId(3);
const OTHER: FolderId = FolderId(4);

fn mail() -> Envelope {
    Envelope {
        from: Mailbox::new("Nord Shop", "news@shop.example"),
        to: vec![Mailbox::new("Jo", "Jo@Example.org")],
        subject: "Deine Bestellung".to_owned(),
        size: 2000,
        list: Some("news.shop.example".to_owned()),
        ..Envelope::default()
    }
}

fn holds_for(condition: &Condition, envelope: &Envelope) -> bool {
    let mine = ["jo@example.org".to_owned()];
    let facts = Facts {
        envelope,
        text: "Grüße vom Nordpol",
        has_attachments: true,
        mine: &mine,
        known_sender: true,
    };
    holds(condition, &facts)
}

fn said(part: Part, compare: Compare, value: &str) -> bool {
    let condition = Condition::Words {
        part,
        compare,
        value: value.to_owned(),
    };
    holds_for(&condition, &mail())
}

#[test]
fn words_are_found_in_each_part_whatever_their_case() {
    assert!(said(Part::Sender, Compare::Contains, "NORD"));
    assert!(said(Part::Sender, Compare::Is, " news@shop.example "));
    assert!(said(Part::Sender, Compare::EndsWith, "@Shop.example"));
    assert!(said(Part::Recipient, Compare::Is, "jo@example.org"));
    assert!(said(Part::Subject, Compare::EndsWith, "bestellung"));
    assert!(said(Part::Text, Compare::Contains, "GRÜß"));
    assert!(!said(Part::Subject, Compare::Is, "Deine"));
    assert!(!said(Part::Sender, Compare::EndsWith, "@shop"));
}

#[test]
fn empty_words_match_nothing() {
    for part in [Part::Sender, Part::Recipient, Part::Subject, Part::Text] {
        for compare in [Compare::Contains, Compare::Is, Compare::EndsWith] {
            assert!(!said(part, compare, "  "), "{part:?} {compare:?}");
        }
    }
}

#[test]
fn the_other_conditions_look_at_the_list_files_size_and_people() {
    let mail = mail();
    assert!(holds_for(
        &Condition::List("News.Shop.Example".to_owned()),
        &mail
    ));
    assert!(!holds_for(
        &Condition::List("shop.example".to_owned()),
        &mail
    ));
    assert!(holds_for(&Condition::HasAttachment, &mail));
    assert!(holds_for(&Condition::LargerThan(1999), &mail));
    assert!(!holds_for(&Condition::LargerThan(2000), &mail));
    assert!(holds_for(&Condition::KnownSender, &mail));
}

#[test]
fn only_to_me_and_among_many_count_every_recipient() {
    let only = Condition::Addressed(Addressed::OnlyMe);
    let many = Condition::Addressed(Addressed::AmongMany);
    let mut mail = mail();
    assert!(holds_for(&only, &mail) && !holds_for(&many, &mail));

    mail.cc = vec![Mailbox::new("", "kim@example.org")];
    assert!(!holds_for(&only, &mail) && holds_for(&many, &mail));

    // Sent to someone else only, as with a blind copy.
    mail.cc = Vec::new();
    mail.to = vec![Mailbox::new("", "kim@example.org")];
    assert!(!holds_for(&only, &mail) && !holds_for(&many, &mail));
}

fn rule(id: i64, matching: Matching, conditions: &[Condition], deeds: &[Deed]) -> Rule {
    Rule {
        id: RuleId(id),
        account: AccountId(1),
        enabled: true,
        definition: RuleDefinition {
            matching,
            conditions: conditions.to_vec(),
            deeds: deeds.to_vec(),
            folder: None,
        },
    }
}

fn fitting(id: i64, deeds: &[Deed]) -> Rule {
    rule(id, Matching::All, &[Condition::KnownSender], deeds)
}

fn done(rules: &[Rule]) -> Vec<(i64, Action)> {
    let envelope = mail();
    let facts = Facts {
        envelope: &envelope,
        text: "",
        has_attachments: false,
        mine: &[],
        known_sender: true,
    };
    let done = evaluate(rules, &facts, &[SHOPPING, OTHER]);
    done.into_iter()
        .map(|(rule, action)| (rule.0, action))
        .collect()
}

#[test]
fn every_deed_becomes_an_action_and_the_move_comes_last() {
    let all = [Deed::MoveTo(SHOPPING), Deed::MarkRead, Deed::Star];

    assert_eq!(
        done(&[fitting(1, &all)]),
        [
            (1, Action::SetSeen(true)),
            (1, Action::Star),
            (1, Action::MoveTo(SHOPPING)),
        ]
    );
    assert_eq!(done(&[fitting(1, &[Deed::Trash])]), [(1, Action::Trash)]);
}

#[test]
fn the_first_move_wins_and_later_marks_still_apply() {
    let rules = [
        fitting(1, &[Deed::Trash]),
        fitting(2, &[Deed::MoveTo(SHOPPING), Deed::Star]),
    ];

    assert_eq!(done(&rules), [(2, Action::Star), (1, Action::Trash)]);
}

#[test]
fn stop_leaves_the_mail_to_no_further_rule() {
    let rules = [
        fitting(1, &[Deed::MarkRead, Deed::Stop]),
        fitting(2, &[Deed::Trash]),
    ];

    assert_eq!(done(&rules), [(1, Action::SetSeen(true))]);
}

#[test]
fn all_needs_every_condition_and_any_one_of_them() {
    let two = [Condition::KnownSender, Condition::HasAttachment];
    let trash = [Deed::Trash];

    assert_eq!(done(&[rule(1, Matching::All, &two, &trash)]), []);
    assert_eq!(done(&[rule(1, Matching::Any, &two, &trash)]).len(), 1);
    assert_eq!(done(&[rule(1, Matching::All, &[], &trash)]), []);
    assert_eq!(done(&[rule(1, Matching::Any, &[], &trash)]), []);
}

#[test]
fn a_rule_that_is_off_or_lost_its_folder_does_nothing_at_all() {
    let mut off = fitting(1, &[Deed::Trash]);
    off.enabled = false;
    let lost = fitting(2, &[Deed::MarkRead, Deed::MoveTo(FolderId(99)), Deed::Stop]);
    let after = fitting(3, &[Deed::Star]);

    assert_eq!(done(&[off, lost, after]), [(3, Action::Star)]);
}

#[test]
fn of_two_rules_about_the_importance_the_first_one_holds() {
    let rule = |id, deed| Rule {
        id: RuleId(id),
        account: AccountId(1),
        enabled: true,
        definition: RuleDefinition {
            matching: Matching::All,
            conditions: vec![Condition::KnownSender],
            deeds: vec![deed],
            folder: None,
        },
    };
    let envelope = mail();
    let facts = Facts {
        envelope: &envelope,
        text: "",
        has_attachments: false,
        mine: &[],
        known_sender: true,
    };
    let rules = [rule(1, Deed::NotImportant), rule(2, Deed::Important)];

    let done = evaluate(&rules, &facts, &[]);

    assert_eq!(done, [(RuleId(1), Action::SetImportant(false))]);
}
