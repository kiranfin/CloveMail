//! That the app has every address watched and takes in the news about it.

use clove_core::mail::{AccountId, Envelope, Flags, FolderRole};
use clove_store::NewMessage;
use clove_sync::{SyncError, SyncState};
use gpui_kit::TestAppContext;

use crate::common::{App, World};

fn add(app: &mut App<'_>, address: &str) {
    app.click("add-address");
    app.type_into("account-address", address);
    app.type_into("account-password", "secret");
    app.click("account-save");
}

fn watched(world: &World) -> Vec<(i64, String)> {
    world.servers.watched.lock().unwrap().clone()
}

#[gpui_kit::test]
fn a_new_address_is_watched_at_once_and_again_after_a_restart(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    add(&mut app, "jo@gmx.de");
    assert_eq!(watched(&world), [(1, "secret".to_owned())]);

    world.start(cx);
    assert_eq!(watched(&world).len(), 2);
}

#[gpui_kit::test]
fn news_of_the_sync_reach_the_window(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");

    world.servers.tell(1, SyncState::UpToDate { mails: 3 });
    app.settle();

    assert_eq!(app.state(1), Some(SyncState::UpToDate { mails: 3 }));
}

#[gpui_kit::test]
fn saving_again_starts_the_sync_over(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");

    app.click(("address", 1_u64));
    app.click("account-save");

    assert_eq!(watched(&world).len(), 2);
}

#[gpui_kit::test]
fn a_removed_address_is_not_watched_any_more(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");

    app.click(("address", 1_u64));
    app.click("account-remove");
    app.click("remove-confirm");

    assert_eq!(*world.servers.forgotten.lock().unwrap(), [AccountId(1)]);
}

#[gpui_kit::test]
fn an_address_without_a_saved_password_says_so(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    world.servers.passwords.lock().unwrap().clear();

    let mut next = world.start(cx);

    let none = SyncState::Failed(SyncError::NoPassword);
    assert_eq!(next.state(1), Some(none));
}

/// Puts one mail into the inbox of the first account, as the sync would.
fn fetched(world: &World) {
    let mut store = world.mail_store();
    let folder = store
        .folder(AccountId(1), FolderRole::Inbox, "INBOX")
        .unwrap();
    let mail = NewMessage {
        uid: 1,
        envelope: Envelope::default(),
        flags: Flags::default(),
        preview: String::new(),
    };
    store.save_messages(folder.id, &[mail]).unwrap();
}

#[gpui_kit::test]
fn mails_of_another_server_do_not_stay(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    fetched(&world);

    app.click(("address", 1_u64));
    app.click("account-save");
    assert_eq!(world.mail_store().inbox(None).unwrap().len(), 1);

    app.click(("address", 1_u64));
    app.click("account-server");
    app.replace("account-host", "imap.elsewhere.example");
    app.type_into("account-password", "secret");
    app.click("account-save");
    assert_eq!(world.mail_store().inbox(None).unwrap().len(), 0);
}
