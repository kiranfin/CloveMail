//! What an address writes with: signature, aliases and the server for sending.

use clove_core::{
    compose::Draft,
    mail::{AccountId, Server, Tls},
};
use clove_sync::ConnectError;
use gpui_kit::TestAppContext;

use crate::common::{App, World};

/// Opens the dialog for an address of an own domain.
fn fill_in(app: &mut App<'_>) {
    app.click("add-address");
    app.type_into("account-address", "jo@example.org");
    app.type_into("account-password", "secret");
}

/// An own domain with a signature and an alias.
fn added(app: &mut App<'_>) {
    fill_in(app);
    app.type_into("account-smtp-host", "smtp.example.org");
    app.click("account-sender");
    app.type_into("account-sender-name", "Jo");
    app.type_into("account-signature", "Jo Doe");
    app.type_into("account-aliases", "info@example.org");
    app.click("account-save");
}

fn drafts(world: &World) -> Vec<Draft> {
    let saved = world.mail_store().drafts().unwrap();
    saved.into_iter().map(|one| one.draft).collect()
}

fn asked_sending(world: &World) -> Vec<(String, u16)> {
    let asked = world.servers.asked_sending.lock().unwrap();
    asked.iter().map(|a| (a.host.clone(), a.port)).collect()
}

#[gpui_kit::test]
fn the_sending_server_is_tried_and_saved_with_the_sender(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);

    added(&mut app);

    assert!(!app.shows("account-save"));
    assert_eq!(
        asked_sending(&world),
        [("smtp.example.org".to_owned(), 587)]
    );
    let send = world.mail_store().send_settings(AccountId(1)).unwrap();
    assert_eq!(
        (send.sender_name.as_str(), send.signature.as_str()),
        ("Jo", "Jo Doe")
    );
    assert_eq!(send.aliases[0].as_str(), "info@example.org");
    let server = Server {
        host: "smtp.example.org".to_owned(),
        port: 587,
        tls: Tls::StartTls,
    };
    assert_eq!(send.server, Some(server));
}

#[gpui_kit::test]
fn a_known_provider_brings_its_sending_server_and_a_refusal_is_said(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    *world.servers.refuses_sending.lock().unwrap() = Some(ConnectError::Rejected);
    app.click("add-address");
    app.type_into("account-address", "jo@gmx.de");
    app.type_into("account-password", "secret");

    app.click("account-save");

    assert_eq!(asked_sending(&world), [("mail.gmx.net".to_owned(), 587)]);
    assert!(app.shows("account-save") && app.accounts().is_empty());
}

#[gpui_kit::test]
fn without_a_sending_server_only_receiving_is_tried(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    fill_in(&mut app);

    app.click("account-save");

    assert_eq!(asked_sending(&world), []);
    assert_eq!(app.accounts().len(), 1);
}

#[gpui_kit::test]
fn the_saved_password_goes_to_no_other_sending_server(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    added(&mut app);

    app.edit(1);
    app.replace("account-smtp-host", "mail.elsewhere.example");
    app.click("account-save");

    assert_eq!(asked_sending(&world).len(), 1, "nothing was sent there");
    assert!(app.shows("account-save"));
}

#[gpui_kit::test]
fn an_alias_writes_and_the_signature_is_in_but_not_kept_alone(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    added(&mut app);

    app.press("ctrl-n");
    app.press("ctrl-w");
    assert!(drafts(&world).is_empty(), "a signature alone is nothing");

    app.press("ctrl-n");
    // A second click closes the choice again, so the keys pick nothing.
    app.click("compose-from");
    app.click("compose-from");
    app.press("down enter");
    assert_eq!(app.label("compose-from"), "jo@example.org");

    app.click("compose-from");
    app.press("down");
    app.press("enter");
    assert_eq!(app.label("compose-from"), "info@example.org");
    app.type_into("compose-subject", "Hi");
    app.press("ctrl-w");

    let draft = drafts(&world).remove(0);
    assert_eq!(draft.from, "info@example.org");
    assert_eq!(draft.text, "\n\n-- \nJo Doe");
}
