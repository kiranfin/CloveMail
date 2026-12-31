//! Adding, changing and removing an address.

use clove_core::mail::AccountSettings;
use clove_sync::ConnectError;
use gpui_kit::TestAppContext;

use crate::{
    common::{App, World},
    servers::Asked,
};

/// The entry of the first address in the side panel.
const FIRST: (&str, u64) = ("address", 1);

fn saved(app: &mut App<'_>) -> Vec<AccountSettings> {
    let accounts = app.accounts();
    accounts
        .into_iter()
        .map(|account| account.settings)
        .collect()
}

fn passwords(world: &World) -> Vec<(String, String)> {
    let saved = world.servers.passwords.lock().unwrap();
    saved.clone().into_iter().collect()
}

fn asked(world: &World) -> usize {
    world.servers.asked.lock().unwrap().len()
}

/// Opens the dialog and types an address and a password.
fn fill_in(app: &mut App<'_>, address: &str, password: &str) {
    app.click("add-address");
    app.type_into("account-address", address);
    app.type_into("account-password", password);
}

fn add(app: &mut App<'_>, address: &str) {
    fill_in(app, address, "secret");
    app.click("account-save");
}

#[gpui_kit::test]
fn a_gmx_address_needs_only_address_and_password(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    app.click("start-add");
    app.type_into("account-address", "jo@gmx.de");
    app.type_into("account-password", "secret");
    app.click("account-save");

    let asked = world.servers.asked.lock().unwrap().clone();
    let expected = Asked {
        user: "jo@gmx.de".to_owned(),
        host: "imap.gmx.net".to_owned(),
        port: 993,
        password: "secret".to_owned(),
    };
    assert_eq!(asked, [expected]);
    assert!(!app.shows("account-save"), "the dialog closes");
    assert!(app.shows(FIRST) && app.shows("start-first"));
    assert_eq!(saved(&mut app)[0].name, "jo@gmx.de");
    let login = "jo@gmx.de at imap.gmx.net".to_owned();
    assert_eq!(passwords(&world), [(login, "secret".to_owned())]);

    let mut next = world.start(cx);
    assert!(next.shows(FIRST), "the next start still has it");
}

#[gpui_kit::test]
fn a_rejected_login_saves_nothing_and_says_so(cx: &mut TestAppContext) {
    let world = World::new();
    *world.servers.refuses.lock().unwrap() = Some(ConnectError::Rejected);
    let mut app = world.start(cx);

    add(&mut app, "jo@web.de");

    assert!(app.shows("account-save") && app.shows("message-heading"));
    assert!(saved(&mut app).is_empty() && passwords(&world).is_empty());

    *world.servers.refuses.lock().unwrap() = None;
    app.click("account-save");
    assert_eq!(saved(&mut app).len(), 1, "the dialog keeps what was typed");
}

#[gpui_kit::test]
fn without_the_microsoft_login_its_addresses_are_explained(cx: &mut TestAppContext) {
    let world = World::new();
    *world.servers.no_microsoft.lock().unwrap() = true;
    let mut app = world.start(cx);

    app.click("add-address");
    app.type_into("account-address", "jo@outlook.de");
    app.click("account-save");

    assert!(app.shows("message-heading") && app.shows("account-save"));
    assert!(!app.shows("account-password"));
    assert_eq!(asked(&world), 0);
    assert_eq!(saved(&mut app).len(), 0);
}

#[gpui_kit::test]
fn an_own_domain_shows_the_guessed_server_to_be_corrected(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    fill_in(&mut app, "jo@example.org", "secret");
    assert!(app.shows("account-host"));
    app.replace("account-host", "mail.example.org");
    // Typing on in the address leaves a server that was typed.
    app.type_into("account-address", "x");
    app.click("account-save");

    assert_eq!(saved(&mut app)[0].server.host, "mail.example.org");
}

#[gpui_kit::test]
fn the_same_address_is_not_added_twice(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");

    add(&mut app, "jo@gmx.de");

    assert!(app.shows("message-heading"));
    assert_eq!(asked(&world), 1);
    assert_eq!(saved(&mut app).len(), 1);
}

#[gpui_kit::test]
fn a_new_name_is_saved_without_asking_the_server(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");

    app.edit(1);
    app.replace("account-name", "Privat");
    app.click("account-save");

    assert_eq!(asked(&world), 1);
    assert_eq!(saved(&mut app)[0].name, "Privat");
    assert_eq!(passwords(&world)[0].1, "secret", "the password stays");
}

#[gpui_kit::test]
fn a_new_password_is_tried_before_it_replaces_the_old_one(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");

    app.edit(1);
    app.type_into("account-password", "newer");
    *world.servers.refuses.lock().unwrap() = Some(ConnectError::Timeout);
    app.click("account-save");
    assert_eq!(passwords(&world)[0].1, "secret");

    *world.servers.refuses.lock().unwrap() = None;
    app.click("account-save");
    assert_eq!(passwords(&world)[0].1, "newer");
}

#[gpui_kit::test]
fn another_server_never_gets_the_saved_password(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");

    app.edit(1);
    app.click("account-server");
    app.replace("account-host", "imap.elsewhere.example");
    app.click("account-save");

    assert_eq!(asked(&world), 1, "the password has to be typed again");
    assert_eq!(saved(&mut app)[0].server.host, "imap.gmx.net");
}

#[gpui_kit::test]
fn removing_asks_first_and_takes_the_password_along(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");

    app.edit(1);
    app.click("account-remove");
    app.click("remove-cancel");
    assert_eq!(saved(&mut app).len(), 1);

    app.click("account-remove");
    app.click("remove-confirm");

    assert!(saved(&mut app).is_empty() && passwords(&world).is_empty());
    assert!(!app.shows(FIRST) && app.shows("start-empty"));
}

#[gpui_kit::test]
fn a_database_that_cannot_be_read_is_said_and_left_alone(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_database("this is no database".repeat(100).as_str());

    let mut app = world.start(cx);

    assert!(app.shows("start-broken"));
    assert!(!app.shows("add-address"));
    assert!(
        !app.shows("no-address"),
        "nobody knows whether there is none"
    );
    assert_eq!(world.database(), "this is no database".repeat(100));
}

#[gpui_kit::test]
fn what_went_wrong_stands_above_the_server_fields(cx: &mut TestAppContext) {
    let world = World::new();
    *world.servers.refuses.lock().unwrap() = Some(ConnectError::Timeout);
    let mut app = world.start(cx);

    add(&mut app, "jo@example.org");

    assert!(app.top("message-heading") < app.top("account-host"));
}

#[gpui_kit::test]
fn a_damaged_database_can_be_made_anew_at_the_next_start(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_database("this is no database".repeat(100).as_str());
    let mut app = world.start(cx);

    app.click("rebuild-database");
    app.settle();

    clove_store::rebuild_if_asked(&world.database_file()).unwrap();
    assert_eq!(world.mail_store().accounts().unwrap().len(), 0);
}
