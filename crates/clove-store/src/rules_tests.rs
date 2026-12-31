use clove_core::{
    mail::{Flags, Mailbox},
    rules::{Condition, Deed, Matching},
};

use super::*;
use crate::{
    NewMessage,
    testing::{Scratch, envelope, inbox, save},
};

struct Setup {
    store: MailStore,
    account: AccountId,
    inbox: FolderId,
    _scratch: Scratch,
}

/// An inbox that was read once, with the mail 1.
fn setup() -> Setup {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, inbox) = inbox(&mut store);
    save(&mut store, inbox, &with_id(1));
    assert_eq!(store.awaiting_rules(inbox).unwrap(), []);
    Setup {
        store,
        account,
        inbox,
        _scratch: scratch,
    }
}

fn with_id(uid: u32) -> NewMessage {
    let mut new = envelope(uid, "x");
    new.envelope.message_id = Some(format!("{uid}@example.org"));
    new
}

impl Setup {
    fn arrives(&mut self, new: &NewMessage) -> MessageKey {
        save(&mut self.store, self.inbox, new).unwrap()
    }

    fn waiting(&mut self) -> Vec<u32> {
        let waiting = self.store.awaiting_rules(self.inbox).unwrap();
        waiting.into_iter().map(|one| one.uid).collect()
    }
}

const RULE: RuleId = RuleId(1);

#[test]
fn only_mails_that_arrive_after_the_first_look_wait_and_only_once() {
    let mut s = setup();
    let key = s.arrives(&with_id(2));
    s.arrives(&with_id(2));
    assert_eq!(s.waiting(), [2]);

    s.store.run_rules(key, &[], 0).unwrap();
    s.arrives(&with_id(2));

    assert_eq!(s.waiting(), Vec::<u32>::new());
}

#[test]
fn mails_of_other_folders_never_wait() {
    let mut s = setup();
    let sent = s.store.folder(s.account, FolderRole::Sent, "Sent").unwrap();

    save(&mut s.store, sent.id, &envelope(9, "x"));

    assert_eq!(s.store.awaiting_rules(sent.id).unwrap(), []);
}

#[test]
fn what_a_rule_does_is_done_noted_for_the_server_and_logged_at_once() {
    let mut s = setup();
    let trash = s
        .store
        .folder(s.account, FolderRole::Trash, "Trash")
        .unwrap();
    let key = s.arrives(&with_id(2));
    let steps = [
        (RULE, Action::SetSeen(true)),
        (RULE, Action::Star),
        (RULE, Action::Trash),
    ];

    assert!(s.store.run_rules(key, &steps, 100).unwrap());

    let mail = s.store.message(key).unwrap().unwrap();
    assert_eq!(mail.folder, trash.id);
    assert_eq!(
        mail.flags,
        Flags {
            seen: true,
            flagged: true,
            answered: false
        }
    );
    let pending = s.store.pending_actions(s.inbox).unwrap();
    let pending: Vec<_> = pending.into_iter().map(|one| one.action).collect();
    assert_eq!(pending, steps.map(|step| step.1));
    let logged = s.store.rule_log(s.account).unwrap();
    let logged: Vec<_> = logged.into_iter().map(|one| one.action).collect();
    assert_eq!(logged, [Action::Trash, Action::Star, Action::SetSeen(true)]);
    assert!(!s.store.run_rules(key, &steps, 101).unwrap(), "once only");
    assert_eq!(s.store.rule_log(s.account).unwrap().len(), 3);
}

#[test]
fn a_mail_the_user_moved_is_left_alone_even_when_it_comes_back() {
    let mut s = setup();
    s.store.folder(s.account, FolderRole::Archive, "A").unwrap();
    let key = s.arrives(&with_id(2));

    s.store.apply(key, Action::Archive).unwrap();
    s.store.apply(key, Action::MoveTo(s.inbox)).unwrap();

    assert_eq!(s.waiting(), Vec::<u32>::new());
}

#[test]
fn a_mail_moved_back_on_another_device_is_not_moved_again() {
    let mut s = setup();
    s.store
        .folder(s.account, FolderRole::Trash, "Trash")
        .unwrap();
    let key = s.arrives(&with_id(2));
    s.store.run_rules(key, &[(RULE, Action::Trash)], 0).unwrap();
    // The server has it in the inbox again, under a new number but with its old date.
    let mut back = with_id(2);
    back.uid = 7;

    let again = s.arrives(&back);

    assert!(
        !s.store
            .run_rules(again, &[(RULE, Action::Trash)], 1)
            .unwrap()
    );
    assert_eq!(s.waiting(), Vec::<u32>::new());
}

#[test]
fn a_new_numbering_starts_over_without_old_mails_counting_as_new() {
    let mut s = setup();

    s.store.set_uidvalidity(s.inbox, 9).unwrap();
    s.arrives(&with_id(5));

    assert_eq!(s.waiting(), Vec::<u32>::new());
}

#[test]
fn the_log_keeps_30_days_and_goes_with_the_account() {
    let mut s = setup();
    let old = s.arrives(&with_id(2));
    let new = s.arrives(&with_id(3));
    s.store.run_rules(old, &[(RULE, Action::Star)], 0).unwrap();

    s.store
        .run_rules(new, &[(RULE, Action::Star)], KEPT + 1)
        .unwrap();

    let logged = s.store.rule_log(s.account).unwrap();
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].message, new);
    s.store.remove_account(s.account).unwrap();
    assert_eq!(crate::testing::count(&s.store, "rule_log"), 0);
}

#[test]
fn rules_come_back_in_their_order_and_the_mail_keeps_its_list() {
    let mut s = setup();
    let definition = RuleDefinition {
        matching: Matching::All,
        conditions: vec![Condition::KnownSender],
        deeds: vec![Deed::Star],
        folder: None,
    };
    let first = s.store.add_rule(s.account, &definition).unwrap();
    let second = s.store.add_rule(s.account, &definition).unwrap();
    let mut new = with_id(2);
    new.envelope.list = Some("news.example.org".to_owned());
    new.envelope.from = Mailbox::new("News", "news@example.org");
    let key = s.arrives(&new);

    let rules = s.store.rules(s.account).unwrap();

    let ids: Vec<_> = rules.iter().map(|rule| rule.id).collect();
    assert_eq!(ids, [first, second]);
    assert!(rules[0].enabled);
    assert_eq!(rules[0].definition, definition);
    let mail = s.store.message(key).unwrap().unwrap();
    assert_eq!(mail.envelope.list, new.envelope.list);
}
