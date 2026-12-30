use clove_core::compose::{Draft, DraftId, Event};

use super::*;
use crate::testing::{Scratch, count, inbox, settings};

const COPY: ServerDraft = ServerDraft {
    uid: 4,
    uidvalidity: 9,
};

fn saved(store: &mut MailStore, account: AccountId, subject: &str, now: i64) -> DraftId {
    let mut draft = Draft::new(account, "jo@example.org".to_owned());
    draft.subject = subject.to_owned();
    store.save_draft(None, &draft, now).unwrap().unwrap()
}

#[test]
fn drafts_are_listed_newest_first_without_those_on_their_way() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, _) = inbox(&mut store);
    let old = saved(&mut store, account, "old", 1);
    let new = saved(&mut store, account, "new", 2);
    let leaving = saved(&mut store, account, "leaving", 3);
    store.queue(leaving, "<a@x>", b"x", 0).unwrap();

    let listed: Vec<_> = store.drafts().unwrap().iter().map(|d| d.id).collect();

    assert_eq!(listed, [new, old]);
}

#[test]
fn a_thrown_away_draft_leaves_its_server_copy_to_be_removed() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, _) = inbox(&mut store);
    let id = saved(&mut store, account, "x", 1);
    assert!(store.keep_server_draft(id, account, COPY).unwrap());

    assert!(store.discard_draft(id).unwrap());

    assert_eq!(count(&store, "drafts"), 0);
    let noted = store.discarded_drafts().unwrap();
    assert_eq!((noted[0].account, noted[0].copy), (account, COPY));
    store.forget_discarded(noted[0].id).unwrap();
    assert_eq!(store.discarded_drafts().unwrap(), []);
}

#[test]
fn a_mail_on_its_way_cannot_be_thrown_away() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, _) = inbox(&mut store);
    let id = saved(&mut store, account, "x", 1);
    store.queue(id, "<a@x>", b"x", 0).unwrap();
    store.move_mail(id, Event::Start, 0).unwrap();

    assert!(!store.discard_draft(id).unwrap());

    assert_eq!(count(&store, "drafts"), 1);
}

#[test]
fn another_sender_account_leaves_the_old_copy_to_be_removed() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (first, _) = inbox(&mut store);
    let second = store.add_account(&settings()).unwrap();
    let id = saved(&mut store, first, "x", 1);
    store.keep_server_draft(id, first, COPY).unwrap();
    let mut draft = store.draft(id).unwrap().unwrap();

    store.save_draft(Some(id), &draft, 2).unwrap();
    assert_eq!(store.server_draft(id).unwrap(), Some(COPY), "same account");
    draft.account = second;
    store.save_draft(Some(id), &draft, 3).unwrap();

    assert_eq!(store.server_draft(id).unwrap(), None);
    assert_eq!(store.discarded_drafts().unwrap()[0].account, first);
    // An upload for the old account that only now is done.
    assert!(!store.keep_server_draft(id, first, COPY).unwrap());
    assert_eq!(store.discarded_drafts().unwrap().len(), 2);
}
