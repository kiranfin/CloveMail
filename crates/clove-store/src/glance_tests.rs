use clove_core::mail::FolderRole;

use crate::testing::{Scratch, envelope, inbox, save};

#[test]
fn a_mail_of_the_inbox_may_get_sentences_until_a_code_is_found_in_it() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (_, folder) = inbox(&mut store);
    let key = save(&mut store, folder, &envelope(1, "Hallo")).unwrap();
    assert!(!store.without_glance(key).unwrap());

    store
        .db
        .execute("UPDATE messages SET code = '123456'", [])
        .unwrap();

    assert!(store.without_glance(key).unwrap());
}

#[test]
fn own_mails_get_no_sentences() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, _) = inbox(&mut store);
    for (uid, role) in [(1, FolderRole::Sent), (2, FolderRole::Drafts)] {
        let folder = store.folder(account, role, &format!("own{uid}")).unwrap();
        let key = save(&mut store, folder.id, &envelope(uid, "Hallo")).unwrap();
        assert!(store.without_glance(key).unwrap(), "{role:?}");
    }
}
