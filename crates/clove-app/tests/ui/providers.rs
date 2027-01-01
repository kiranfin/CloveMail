//! Picking the provider of an address in its dialog.

use gpui_kit::TestAppContext;

use crate::common::World;

/// The tile of Google, behind "automatic".
const GOOGLE: (&str, usize) = ("account-provider", 1);

fn asked(world: &World) -> Vec<(String, String)> {
    let asked = world.servers.asked.lock().unwrap();
    asked
        .iter()
        .map(|a| (a.host.clone(), a.password.clone()))
        .collect()
}

#[gpui_kit::test]
fn an_own_domain_at_google_gets_the_servers_of_google(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    app.click("add-address");
    app.type_into("account-address", "jo@example.org");
    app.type_into("account-password", "secret");
    app.type_into("account-host", "mail.typed.example");

    app.click(GOOGLE);
    app.click("account-save");

    let google = ("imap.gmail.com".to_owned(), "secret".to_owned());
    assert_eq!(asked(&world), [google]);
    let sending = world.servers.asked_sending.lock().unwrap();
    assert_eq!(sending[0].host, "smtp.gmail.com");
    assert_eq!(app.accounts()[0].settings.server.host, "imap.gmail.com");
}

#[gpui_kit::test]
fn another_provider_never_gets_the_saved_password(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    app.click("add-address");
    app.type_into("account-address", "jo@example.org");
    app.type_into("account-password", "secret");
    app.click("account-save");
    assert_eq!(asked(&world).len(), 1);

    app.edit(1);
    app.click(GOOGLE);
    app.click("account-save");

    assert_eq!(asked(&world).len(), 1, "nothing was sent to Google");
    assert!(app.shows("account-save"));
}
