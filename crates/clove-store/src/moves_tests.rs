use clove_core::mail::{Action, FolderId, FolderRole, MessageKey};

use super::*;
use crate::{
    NewMessage,
    testing::{Scratch, envelope, inbox, save},
};

struct Setup {
    store: MailStore,
    inbox: FolderId,
    archive: FolderId,
    trash: FolderId,
    key: MessageKey,
    mail: NewMessage,
    _scratch: Scratch,
}

fn setup() -> Setup {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, inbox) = inbox(&mut store);
    let archive = store.folder(account, FolderRole::Archive, "A").unwrap().id;
    let trash = store.folder(account, FolderRole::Trash, "T").unwrap().id;
    let mut mail = envelope(5, "x");
    mail.envelope.message_id = Some("<x@y>".to_owned());
    let key = save(&mut store, inbox, &mail).unwrap();
    Setup {
        store,
        inbox,
        archive,
        trash,
        key,
        mail,
        _scratch: scratch,
    }
}

impl Setup {
    fn place(&self) -> (FolderId, u32) {
        let mail = self.store.message(self.key).unwrap().unwrap();
        (mail.folder, mail.uid)
    }

    fn waiting(&self, folder: FolderId) -> Vec<PendingAction> {
        self.store.pending_actions(folder).unwrap()
    }
}

#[test]
fn a_moved_mail_keeps_its_entry_and_gets_the_number_of_the_server() {
    let mut s = setup();

    let from = s.store.apply(s.key, Action::Archive).unwrap();

    assert_eq!(from, Applied::Moved { from: s.inbox });

    assert_eq!(s.place(), (s.archive, 0));
    assert_eq!(s.store.uids(s.archive).unwrap(), [] as [u32; 0]);
    let done = s.waiting(s.inbox)[0];
    assert_eq!(s.store.finish_move(s.inbox, &done, Some(9)).unwrap(), None);
    assert_eq!(s.place(), (s.archive, 9));
}

#[test]
fn a_move_taken_back_before_it_was_sent_sends_nothing() {
    let mut s = setup();
    s.store.apply(s.key, Action::Archive).unwrap();

    s.store.apply(s.key, Action::MoveTo(s.inbox)).unwrap();

    assert_eq!(s.place(), (s.inbox, 5));
    assert_eq!(s.waiting(s.inbox).len(), 0);
}

#[test]
fn a_second_move_replaces_the_first_and_a_mark_goes_ahead_of_it() {
    let mut s = setup();
    s.store.apply(s.key, Action::Archive).unwrap();

    s.store.apply(s.key, Action::Trash).unwrap();
    s.store.apply(s.key, Action::SetSeen(true)).unwrap();

    let waiting: Vec<_> = s.waiting(s.inbox).iter().map(|p| p.action).collect();
    assert_eq!(waiting, [Action::SetSeen(true), Action::Trash]);
    assert_eq!(s.place(), (s.trash, 0));
}

#[test]
fn a_move_taken_back_while_it_was_sent_is_moved_back_from_there() {
    let mut s = setup();
    s.store.apply(s.key, Action::Archive).unwrap();
    let under_way = s.waiting(s.inbox)[0];
    s.store.apply(s.key, Action::MoveTo(s.inbox)).unwrap();

    let follow = s.store.finish_move(s.inbox, &under_way, Some(9)).unwrap();

    assert_eq!(follow, Some(s.archive));
    let back = s.waiting(s.archive)[0];
    assert_eq!((back.uid, back.action), (9, Action::MoveTo(s.inbox)));
    assert_eq!(s.place(), (s.inbox, 0));
}

#[test]
fn a_look_finds_a_moved_mail_again_and_keeps_its_entry() {
    let mut s = setup();
    s.store.apply(s.key, Action::Archive).unwrap();
    let done = s.waiting(s.inbox)[0];
    s.store.finish_move(s.inbox, &done, None).unwrap();
    assert_eq!(s.store.unnumbered(s.archive).unwrap(), [s.key]);

    s.mail.uid = 12;
    assert_eq!(save(&mut s.store, s.archive, &s.mail), Some(s.key));

    assert_eq!(s.place(), (s.archive, 12));
    assert_eq!(s.store.unnumbered(s.archive).unwrap().len(), 0);
}

#[test]
fn a_refused_move_leaves_nothing_behind() {
    let mut s = setup();
    s.store.apply(s.key, Action::Archive).unwrap();
    let refused = s.waiting(s.inbox)[0];

    s.store.refuse_move(&refused).unwrap();

    assert_eq!(s.store.message(s.key).unwrap(), None);
    assert!(save(&mut s.store, s.inbox, &s.mail).is_some());
}

#[test]
fn a_mail_does_not_go_to_the_folder_of_another_account() {
    let mut s = setup();
    let account = s.store.add_account(&crate::testing::settings()).unwrap();
    let other = s.store.folder(account, FolderRole::Inbox, "INBOX").unwrap();

    let moved = s.store.apply(s.key, Action::MoveTo(other.id)).unwrap();

    assert_eq!(moved, Applied::Unchanged);

    assert_eq!(s.place(), (s.inbox, 5));
}
