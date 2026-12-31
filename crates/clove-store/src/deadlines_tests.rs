use clove_core::{
    mail::{Action, FolderRole},
    rules::RuleId,
};

use super::*;
use crate::{
    ListedFolder, NewMessage,
    testing::{Scratch, count, envelope, inbox, save},
};

struct Setup {
    store: MailStore,
    account: AccountId,
    inbox: FolderId,
    trash: FolderId,
    _scratch: Scratch,
}

fn setup() -> Setup {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, inbox) = inbox(&mut store);
    let listed = |name: &str, role| ListedFolder {
        name: name.to_owned(),
        role,
        delimiter: None,
        selectable: true,
    };
    let there = [
        listed("INBOX", Some(FolderRole::Inbox)),
        listed("Trash", Some(FolderRole::Trash)),
    ];
    store.set_folders(account, &there).unwrap();
    let trash = store.trash(account).unwrap().unwrap();
    Setup {
        store,
        account,
        inbox,
        trash,
        _scratch: scratch,
    }
}

fn mail(message_id: Option<&str>) -> NewMessage {
    let mut new = envelope(1, "x");
    new.envelope.message_id = message_id.map(str::to_owned);
    new
}

impl Setup {
    /// A rule throws a new mail away for 2 days at second 0, and the server takes it.
    fn thrown_away(&mut self, new: &NewMessage) -> MessageKey {
        let key = save(&mut self.store, self.inbox, new).unwrap();
        let step = [(RuleId(1), Action::TrashFor(2))];
        self.store
            .apply_rule(key, RuleId(1), &[step[0].1], 0)
            .unwrap();
        let sent = self.store.pending_actions(self.inbox).unwrap();
        assert_eq!(sent[0].action, Action::Trash);
        self.store
            .finish_move(self.inbox, &sent[0], Some(7))
            .unwrap();
        key
    }
}

#[test]
fn a_mail_is_due_once_its_days_have_passed() {
    let mut s = setup();
    s.thrown_away(&mail(Some("a@b")));

    assert_eq!(
        s.store.expired(s.account, 2 * DAY - 1).unwrap(),
        Vec::<u32>::new()
    );
    assert_eq!(s.store.expired(s.account, 2 * DAY).unwrap(), [7]);
    let logged = s.store.rule_log(s.account).unwrap();
    assert_eq!(logged[0].action, Action::TrashFor(2));

    s.store.remove_expired(s.trash, &[7]).unwrap();
    assert_eq!(count(&s.store, "trash_deadlines"), 0);
    assert_eq!(s.store.folder_mails(s.trash).unwrap().len(), 0);
}

#[test]
fn a_mail_the_user_takes_out_loses_its_deadline_for_good() {
    let mut s = setup();
    let key = s.thrown_away(&mail(Some("a@b")));

    s.store.apply(key, Action::MoveTo(s.inbox)).unwrap();
    s.store.apply(key, Action::Trash).unwrap();

    assert_eq!(count(&s.store, "trash_deadlines"), 0);
}

#[test]
fn a_mail_seen_outside_the_trash_loses_its_deadline() {
    let mut s = setup();
    s.thrown_away(&mail(Some("a@b")));
    s.store.settle_deadlines(s.account, 0).unwrap();
    assert_eq!(count(&s.store, "trash_deadlines"), 1);

    // Moved on another device: gone from the trash, new in the inbox.
    s.store.remove_messages(s.trash, &[7]).unwrap();
    save(&mut s.store, s.inbox, &mail(Some("a@b"))).unwrap();
    s.store.settle_deadlines(s.account, 0).unwrap();

    assert_eq!(count(&s.store, "trash_deadlines"), 0);
}

#[test]
fn a_mail_that_is_nowhere_is_waited_for_a_while() {
    let mut s = setup();
    s.thrown_away(&mail(Some("a@b")));
    s.store.remove_messages(s.trash, &[7]).unwrap();

    s.store
        .settle_deadlines(s.account, 2 * DAY + WAITED)
        .unwrap();
    assert_eq!(count(&s.store, "trash_deadlines"), 1);
    s.store
        .settle_deadlines(s.account, 2 * DAY + WAITED + 1)
        .unwrap();
    assert_eq!(count(&s.store, "trash_deadlines"), 0);
}

#[test]
fn a_mail_without_a_message_id_is_moved_but_never_deleted() {
    let mut s = setup();
    s.thrown_away(&mail(None));

    assert_eq!(
        s.store.expired(s.account, i64::MAX).unwrap(),
        Vec::<u32>::new()
    );
    assert_eq!(s.store.folder_mails(s.trash).unwrap().len(), 1);
}
