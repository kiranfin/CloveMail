use clove_core::mail::{AccountId, FolderRole};

use crate::{
    Folder, ListedFolder, MailStore, ask_rebuild, rebuild_if_asked,
    testing::{Scratch, count, inbox},
};

fn listed(name: &str) -> ListedFolder {
    ListedFolder {
        name: name.to_owned(),
        role: (name == "INBOX").then_some(FolderRole::Inbox),
        delimiter: Some("/".to_owned()),
        selectable: true,
    }
}

const THERE: [&str; 3] = ["INBOX", "Alt", "Reisen"];

/// An address with `Alt` hidden, `Reisen` and then the inbox as favorites.
fn marked(store: &mut MailStore) -> AccountId {
    let (account, inbox) = inbox(store);
    store.set_folders(account, &THERE.map(listed)).unwrap();
    let alt = named(store, account, "Alt").id;
    let reisen = named(store, account, "Reisen").id;
    store.set_hidden(account, alt, true).unwrap();
    store.set_favorite(account, reisen, true).unwrap();
    store.set_favorite(account, inbox, true).unwrap();
    // Asked for again, it stays where it is.
    store.set_favorite(account, reisen, true).unwrap();
    store.set_opened(account, "", true).unwrap();
    store.set_opened(account, "Reisen", true).unwrap();
    account
}

fn named(store: &MailStore, account: AccountId, name: &str) -> Folder {
    let folders = store.folders(account).unwrap();
    folders.into_iter().find(|f| f.name == name).unwrap()
}

#[test]
fn marks_and_open_folders_survive_reopening_a_sync_and_a_rename() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let account = marked(&mut store);
    drop(store);

    let mut store = scratch.store();
    store.set_folders(account, &THERE.map(listed)).unwrap();
    let alt = named(&store, account, "Alt").id;
    store.rename_folder(account, alt, "Ganz alt").unwrap();

    assert!(named(&store, account, "Ganz alt").hidden);
    assert_eq!(named(&store, account, "Reisen").favorite, Some(1));
    assert_eq!(named(&store, account, "INBOX").favorite, Some(2));
    assert_eq!(store.opened().unwrap().len(), 2);
}

#[test]
fn marks_and_open_folders_can_be_taken_back() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let account = marked(&mut store);
    let alt = named(&store, account, "Alt").id;
    let reisen = named(&store, account, "Reisen").id;

    store.set_hidden(account, alt, false).unwrap();
    store.set_favorite(account, reisen, false).unwrap();
    store.set_opened(account, "Reisen", false).unwrap();

    assert!(!named(&store, account, "Alt").hidden);
    assert_eq!(named(&store, account, "Reisen").favorite, None);
    assert_eq!(store.opened().unwrap(), [(account, String::new())]);
}

#[test]
fn a_database_made_anew_keeps_them() {
    let scratch = Scratch::new();
    let account = marked(&mut scratch.store());

    ask_rebuild(&scratch.file()).unwrap();
    rebuild_if_asked(&scratch.file()).unwrap();

    let store = scratch.store();
    assert!(named(&store, account, "Alt").hidden);
    assert_eq!(named(&store, account, "Reisen").favorite, Some(1));
    assert_eq!(store.opened().unwrap().len(), 2);
}

#[test]
fn removing_an_address_forgets_what_was_open() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let account = marked(&mut store);

    store.remove_account(account).unwrap();

    assert_eq!(count(&store, "opened"), 0);
}

#[test]
fn the_order_of_folders_survives_a_sync_and_a_database_made_anew() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let account = marked(&mut store);
    let alt = named(&store, account, "Alt").id;
    let reisen = named(&store, account, "Reisen").id;

    store.order_folders(account, &[reisen, alt]).unwrap();
    store.set_folders(account, &THERE.map(listed)).unwrap();
    drop(store);
    ask_rebuild(&scratch.file()).unwrap();
    rebuild_if_asked(&scratch.file()).unwrap();

    let store = scratch.store();
    assert_eq!(named(&store, account, "Reisen").place, Some(1));
    assert_eq!(named(&store, account, "Alt").place, Some(2));
    assert_eq!(named(&store, account, "INBOX").place, None);
}
