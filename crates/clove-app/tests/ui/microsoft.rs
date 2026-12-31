//! The Microsoft login in the dialog. The test plays the browser.

use clove_core::{
    UiLanguage,
    mail::{AccountSettings, SendWay, SignIn},
};
use clove_sync::{ConnectError, LoginError, Tokens};
use gpui_kit::TestAppContext;

use crate::common::{App, World};

fn saved(app: &mut App<'_>) -> Vec<AccountSettings> {
    let accounts = app.accounts();
    accounts.into_iter().map(|a| a.settings).collect()
}

fn started(world: &World) -> usize {
    world.servers.sign_ins.lock().unwrap().len()
}

fn logins(world: &World) -> usize {
    world.servers.logins.lock().unwrap().len()
}

fn asked(world: &World) -> Vec<(String, String)> {
    let asked = world.servers.asked.lock().unwrap();
    asked
        .iter()
        .map(|a| (a.host.clone(), a.password.clone()))
        .collect()
}

/// Comes back from the browser.
fn browser(app: &mut App<'_>, world: &World, outcome: Result<(), LoginError>) {
    let answer = world.servers.browser.lock().unwrap().take().unwrap();
    let hour = std::time::Duration::from_secs(3600);
    let tokens = outcome.map(|()| Tokens::new("access".into(), "refresh".into(), hour));
    assert!(answer.send(tokens).is_ok(), "nobody waits for the browser");
    app.settle();
}

fn start(app: &mut App<'_>, address: &str) {
    app.click("add-address");
    app.type_into("account-address", address);
    app.click("account-save");
}

#[gpui_kit::test]
fn an_outlook_address_is_added_through_the_browser(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    start(&mut app, "jo@outlook.de");
    assert!(app.shows("account-browser-again"));
    assert!(!app.shows("account-password") && !app.shows("account-server"));
    browser(&mut app, &world, Ok(()));

    let account = saved(&mut app).remove(0);
    assert_eq!(account.sign_in, SignIn::Microsoft);
    let imap = "outlook.office365.com".to_owned();
    assert_eq!(asked(&world), [(imap, "token access".to_owned())]);
    let sending = world.servers.asked_sending.lock().unwrap().clone();
    assert_eq!(sending[0].host, "smtp-mail.outlook.com");
    assert_eq!(logins(&world), 1);
    assert!(world.servers.passwords.lock().unwrap().is_empty());
    assert_eq!(world.servers.watched.lock().unwrap()[0].1, "token saved");

    drop(app);
    let mut next = world.start(cx);
    assert_eq!(saved(&mut next)[0].sign_in, SignIn::Microsoft);
    assert_eq!(world.servers.watched.lock().unwrap().len(), 2);
}

#[gpui_kit::test]
fn a_university_address_can_be_sent_to_microsoft(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.click("add-address");
    app.type_into("account-address", "jo@uni.example");
    app.click("account-microsoft");
    assert!(!app.shows("account-password"));
    app.click("account-save");
    browser(&mut app, &world, Ok(()));

    assert_eq!(saved(&mut app)[0].sign_in, SignIn::Microsoft);
    let sending = world.servers.asked_sending.lock().unwrap().clone();
    assert_eq!(sending[0].host, "smtp.office365.com");
}

#[gpui_kit::test]
fn a_no_in_the_browser_keeps_what_was_typed(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    start(&mut app, "jo@hotmail.com");
    browser(&mut app, &world, Err(LoginError::Denied));

    assert!(app.shows("message-heading") && app.shows("account-save"));
    assert!(saved(&mut app).is_empty() && asked(&world).is_empty());
    app.click("account-save");
    assert_eq!(started(&world), 2, "it can be tried again");
}

#[gpui_kit::test]
fn a_mailbox_that_says_no_is_asked_again_without_a_new_login(cx: &mut TestAppContext) {
    let world = World::new();
    *world.servers.refuses.lock().unwrap() = Some(ConnectError::Rejected);
    let mut app = world.start(cx);

    start(&mut app, "jo@outlook.de");
    browser(&mut app, &world, Ok(()));
    assert!(app.shows("message-heading"));
    assert!(saved(&mut app).is_empty() && logins(&world) == 0);

    *world.servers.refuses.lock().unwrap() = None;
    app.click("account-save");

    assert_eq!(started(&world), 1);
    assert_eq!(saved(&mut app).len(), 1);
}

#[gpui_kit::test]
fn another_account_in_the_browser_can_be_replaced(cx: &mut TestAppContext) {
    let world = World::new();
    *world.servers.refuses.lock().unwrap() = Some(ConnectError::Rejected);
    let mut app = world.start(cx);
    start(&mut app, "jo@outlook.de");

    let answer = world.servers.browser.lock().unwrap().take().unwrap();
    let hour = std::time::Duration::from_secs(3600);
    let tokens = Tokens::new("access".into(), "refresh".into(), hour);
    let tokens = tokens.signed_in_as("kim@outlook.de");
    assert!(answer.send(Ok(tokens)).is_ok());
    app.settle();

    assert!(app.shows("account-imap-page"));
    *world.servers.refuses.lock().unwrap() = None;
    app.click("account-sign-in-again");
    browser(&mut app, &world, Ok(()));
    assert_eq!(saved(&mut app).len(), 1);
}

#[gpui_kit::test]
fn a_denied_login_offers_a_text_for_the_administrator(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    start(&mut app, "jo@outlook.de");
    browser(&mut app, &world, Err(LoginError::Denied));

    app.click("account-copy-request");

    let copied = app.cx.read_from_clipboard().and_then(|item| item.text());
    assert!(copied.unwrap().contains("Clove Mail"));
}

#[gpui_kit::test]
fn closing_the_dialog_gives_the_login_up(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    start(&mut app, "jo@outlook.de");
    app.click("account-cancel");

    let answer = world.servers.browser.lock().unwrap().take().unwrap();
    assert!(answer.is_closed());
    assert_eq!(saved(&mut app).len(), 0);
}

#[gpui_kit::test]
fn a_saved_address_keeps_its_login_and_can_get_a_new_one(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    start(&mut app, "jo@outlook.de");
    browser(&mut app, &world, Ok(()));

    app.edit(1);
    app.replace("account-name", "Privat");
    app.click("account-save");
    assert_eq!(saved(&mut app)[0].name, "Privat");
    assert_eq!(started(&world), 1, "a new name needs no login");

    app.edit(1);
    app.click("account-sign-in-again");
    browser(&mut app, &world, Ok(()));
    assert_eq!(started(&world), 2);
    assert!(!app.shows("account-save"), "the dialog closes");
}

#[gpui_kit::test]
fn removing_the_address_removes_its_login(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    start(&mut app, "jo@outlook.de");
    browser(&mut app, &world, Ok(()));

    app.edit(1);
    app.click("account-remove");
    app.click("remove-confirm");

    assert_eq!(saved(&mut app).len(), 0);
    assert_eq!(logins(&world), 0);
}

#[gpui_kit::test]
fn the_login_speaks_english_too(cx: &mut TestAppContext) {
    let mut world = World::new();
    world.windows_speaks = UiLanguage::English;
    let mut app = world.start(cx);

    start(&mut app, "jo@outlook.de");

    assert!(app.shows("account-browser-again"));
    browser(&mut app, &world, Err(LoginError::TimedOut));
    assert!(app.shows("message-heading"));
}

#[gpui_kit::test]
fn an_address_whose_sending_server_says_no_is_added_all_the_same(cx: &mut TestAppContext) {
    let world = World::new();
    *world.servers.refuses_sending.lock().unwrap() = Some(ConnectError::Rejected);
    let mut app = world.start(cx);

    start(&mut app, "jo@outlook.de");
    browser(&mut app, &world, Ok(()));

    assert_eq!(saved(&mut app).len(), 1);
}

#[gpui_kit::test]
fn an_address_that_sends_through_graph_can_be_allowed_to(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    start(&mut app, "jo@outlook.de");
    browser(&mut app, &world, Ok(()));
    let id = app.accounts()[0].id;
    world.mail_store().set_send_way(id, SendWay::Graph).unwrap();

    app.edit(1);
    app.click("account-sign-in-again");
    browser(&mut app, &world, Ok(()));

    assert_eq!(*world.servers.asked_graph.lock().unwrap(), [false, true]);
    assert_eq!(world.mail_store().send_way(id).unwrap(), SendWay::Graph);
}

#[gpui_kit::test]
fn another_mailbox_tries_its_sending_server_again(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    start(&mut app, "jo@outlook.de");
    browser(&mut app, &world, Ok(()));
    let id = app.accounts()[0].id;
    world.mail_store().set_send_way(id, SendWay::Graph).unwrap();

    app.edit(1);
    app.replace("account-address", "kim@outlook.de");
    app.replace("account-name", "Kim");
    app.click("account-save");
    browser(&mut app, &world, Ok(()));

    assert_eq!(world.mail_store().send_way(id).unwrap(), SendWay::Smtp);
}
