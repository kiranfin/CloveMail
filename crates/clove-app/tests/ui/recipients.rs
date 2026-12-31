//! Recipients: who is offered, and that everything works with the keyboard alone.

use clove_core::{
    compose::Draft,
    mail::{AccountId, Envelope, Flags, FolderRole, Mailbox},
};
use clove_store::NewMessage;
use gpui_kit::TestAppContext;

use crate::common::{App, World};

const FIRST_OFFERED: (&str, u64) = ("compose-to-suggestion", 0);

fn mail(uid: u32, name: &str, address: &str) -> NewMessage {
    NewMessage {
        uid,
        envelope: Envelope {
            from: Mailbox::new(name, address),
            received: i64::from(uid),
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    }
}

/// A new mail, after mail came from Max and from Mia.
fn writing<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click("add-address");
    app.type_into("account-address", "jo@gmx.de");
    app.type_into("account-password", "secret");
    app.click("account-save");
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Inbox, "INBOX");
    let mails = [
        mail(1, "Max Muster", "max@example.org"),
        mail(2, "Mia", "mia@example.org"),
    ];
    store.save_messages(folder.unwrap().id, &mails).unwrap();
    app.press("ctrl-n");
    app
}

/// What was saved after the draft was closed.
fn closed(app: &mut App<'_>, world: &World) -> Draft {
    app.press("ctrl-w");
    world.mail_store().drafts().unwrap().remove(0).draft
}

fn addresses(boxes: &[Mailbox]) -> Vec<&str> {
    boxes.iter().map(Mailbox::address).collect()
}

/// Types where the keyboard is.
fn keys(app: &mut App<'_>, text: &str) {
    app.cx.simulate_input(text);
    app.settle();
}

#[gpui_kit::test]
fn somebody_is_picked_with_arrows_and_enter_or_tab(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);

    keys(&mut app, "m");
    assert!(app.shows(FIRST_OFFERED));
    // Mia wrote last and comes first, Max is below.
    app.press("down");
    app.press("enter");
    assert!(!app.shows(FIRST_OFFERED) && app.shows(("compose-to-chip", 0_u64)));
    keys(&mut app, "mi");
    app.press("tab");
    keys(&mut app, "m");
    assert!(!app.shows(FIRST_OFFERED), "both are named already");

    app.press("backspace");
    let draft = closed(&mut app, &world);
    assert_eq!(addresses(&draft.to), ["max@example.org", "mia@example.org"]);
    assert_eq!(draft.to[0].name(), "Max Muster");
}

#[gpui_kit::test]
fn typed_addresses_become_chips_and_backspace_takes_them_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);

    keys(&mut app, "kim@example.org, lee@ex, ");
    assert!(app.shows(("compose-to-chip", 1_u64)));
    // What is no address comes back to be fixed, what is one goes.
    app.press("backspace");
    assert!(!app.shows(("compose-to-chip", 1_u64)));
    keys(&mut app, "ample.org");
    app.press("enter");
    app.press("backspace");
    keys(&mut app, "Sam <sam@example.org>");

    let draft = closed(&mut app, &world);
    assert_eq!(addresses(&draft.to), ["kim@example.org", "sam@example.org"]);
}

#[gpui_kit::test]
fn escape_closes_the_list_and_a_forgotten_one_stays_away(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);

    keys(&mut app, "m");
    app.press("escape");
    assert!(!app.shows(FIRST_OFFERED) && app.shows("composer"));
    keys(&mut app, "i");
    assert!(app.shows(FIRST_OFFERED));
    app.press("shift-delete");

    assert!(!app.shows(FIRST_OFFERED));
    let known = world.mail_store().contacts().unwrap();
    assert_eq!(known.len(), 1);
    assert_eq!(known[0].address, "max@example.org");
}

#[gpui_kit::test]
fn a_click_picks_and_the_cross_takes_away(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);
    keys(&mut app, "max");

    app.click(FIRST_OFFERED);
    assert!(app.shows(("compose-to-chip", 0_u64)));
    keys(&mut app, "mi");
    app.click(("compose-to-forget", 0_u64));
    assert!(!app.shows(FIRST_OFFERED));
    app.click(("compose-to-remove", 0_u64));
    assert!(!app.shows(("compose-to-chip", 0_u64)));
}
