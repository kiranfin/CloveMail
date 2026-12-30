//! An address whose Microsoft login expired: the mark, the notice and the way back in.

use clove_core::{
    UiLanguage,
    mail::{AccountId, Envelope, Flags, FolderRole},
};
use clove_store::NewMessage;
use clove_sync::{ConnectError, SyncState, Tokens};
use gpui_kit::TestAppContext;

use crate::common::{App, World};

const NOTICE: (&str, u64) = ("login-expired", 1);
const AGAIN: (&str, u64) = ("sign-in-again", 1);
const ENTRY: (&str, u64) = ("address", 1);

/// Comes back from the browser with a login.
fn browser(app: &mut App<'_>, world: &World) {
    let answer = world.servers.browser.lock().unwrap().take().unwrap();
    let hour = std::time::Duration::from_secs(3600);
    let tokens = Tokens::new("access".into(), "refresh".into(), hour);
    assert!(
        answer.send(Ok(tokens)).is_ok(),
        "nobody waits for the browser"
    );
    app.settle();
}

fn add_outlook(app: &mut App<'_>, world: &World) {
    app.click("add-address");
    app.type_into("account-address", "jo@outlook.de");
    app.click("account-save");
    browser(app, world);
}

fn expire(app: &mut App<'_>, world: &World) {
    let expired = SyncState::Failed(ConnectError::Expired.into());
    world.servers.tell(1, expired);
    app.settle();
}

/// Puts one mail into the inbox, as the sync would.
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
fn an_expired_login_is_marked_and_the_mails_stay(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add_outlook(&mut app, &world);
    fetched(&world);
    app.click("nav-inbox");
    assert!(!app.shows(NOTICE));

    expire(&mut app, &world);

    assert!(app.shows(NOTICE) && app.shows(AGAIN));
    assert!(app.label(ENTRY).contains("Anmeldung abgelaufen"));
    assert!(!app.shows("inbox-trouble"), "it is said once");
    assert_eq!(world.mail_store().inbox(i64::MAX).unwrap().len(), 1);
    assert!(app.shows(("mail", 1_u64)), "what was loaded can be read");
}

#[gpui_kit::test]
fn the_notice_leads_through_the_browser_and_goes_away(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add_outlook(&mut app, &world);
    expire(&mut app, &world);

    app.click(AGAIN);
    assert!(app.shows("account-browser-again"));
    browser(&mut app, &world);

    assert!(!app.shows("account-save") && !app.shows(NOTICE));
    assert!(!app.label(ENTRY).contains("abgelaufen"));
    assert_eq!(world.servers.watched.lock().unwrap().len(), 2);
}

#[gpui_kit::test]
fn a_saved_login_that_is_gone_counts_as_expired(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add_outlook(&mut app, &world);
    world.servers.logins.lock().unwrap().clear();

    let mut next = world.start(cx);

    assert!(next.shows(NOTICE) && next.shows(AGAIN));
}

#[gpui_kit::test]
fn a_build_without_the_login_offers_no_button(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add_outlook(&mut app, &world);
    *world.servers.no_microsoft.lock().unwrap() = true;

    expire(&mut app, &world);

    assert!(app.shows(NOTICE) && !app.shows(AGAIN));
}

#[gpui_kit::test]
fn the_mark_speaks_english_too(cx: &mut TestAppContext) {
    let mut world = World::new();
    world.windows_speaks = UiLanguage::English;
    let mut app = world.start(cx);
    add_outlook(&mut app, &world);

    expire(&mut app, &world);

    assert!(app.label(ENTRY).contains("Sign in expired"));
}
