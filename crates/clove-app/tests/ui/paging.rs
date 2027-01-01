//! A long list takes on its rows bit by bit, while "all" still means every mail.

use clove_core::mail::{AccountId, Envelope, Flags, FolderRole, Mailbox};
use clove_store::NewMessage;
use clove_sync::SyncState;
use gpui_kit::{ScrollDelta, TestAppContext, point, px, test::TestWindowExt as _};

use crate::common::{App, World};

/// 450 mails, so that the list needs three steps. The oldest has the key 1.
fn long_inbox<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click("add-address");
    app.type_into("account-address", "jo@gmx.de");
    app.type_into("account-password", "secret");
    app.click("account-save");
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Inbox, "INBOX");
    let mails: Vec<_> = (1..=450)
        .map(|uid| NewMessage {
            uid,
            envelope: Envelope {
                from: Mailbox::new("Max", "max@example.org"),
                subject: format!("Mail {uid}"),
                received: i64::from(uid),
                ..Envelope::default()
            },
            flags: Flags::default(),
            preview: String::new(),
        })
        .collect();
    store.save_messages(folder.unwrap().id, &mails).unwrap();
    world.servers.tell(1, SyncState::UpToDate { mails: 450 });
    app.settle();
    app.click("nav-inbox");
    app
}

fn wheel_to_the_end(app: &mut App<'_>) {
    let down = ScrollDelta::Pixels(point(px(0.), px(-100_000.)));
    app.cx
        .update(|window, cx| window.scroll("mail-list", down, cx));
    app.settle();
}

#[gpui_kit::test]
fn the_wheel_reaches_the_oldest_mail_in_steps(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = long_inbox(&world, cx);

    wheel_to_the_end(&mut app);
    // The end of the first 200, which are the mails 450 down to 251.
    assert!(app.shows(("mail", 251_u64)) && !app.shows(("mail", 1_u64)));

    wheel_to_the_end(&mut app);
    wheel_to_the_end(&mut app);
    assert!(app.shows(("mail", 1_u64)));
}

#[gpui_kit::test]
fn the_end_of_the_list_shows_that_more_is_loading(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = long_inbox(&world, cx);

    let down = ScrollDelta::Pixels(point(px(0.), px(-100_000.)));
    app.cx
        .update(|window, cx| window.scroll("mail-list", down, cx));
    // Not settled yet, which would wait the moment out.
    app.cx.run_until_parked();
    app.cx.update(|window, _| window.refresh());
    app.cx.run_until_parked();
    assert!(app.shows("mail-loading") && !app.shows(("mail", 250_u64)));

    app.settle();
    assert!(!app.shows("mail-loading"));
}

#[gpui_kit::test]
fn with_reduced_motion_nothing_waits_at_the_end(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = long_inbox(&world, cx);
    app.cx.update(|_, cx| cx.set_reduce_motion(true));

    let down = ScrollDelta::Pixels(point(px(0.), px(-100_000.)));
    app.cx
        .update(|window, cx| window.scroll("mail-list", down, cx));
    app.cx.run_until_parked();
    app.cx.update(|window, _| window.refresh());
    app.cx.run_until_parked();

    assert!(!app.shows("mail-loading"));
}

#[gpui_kit::test]
fn all_means_every_mail_and_not_only_the_rows_so_far(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = long_inbox(&world, cx);

    app.click("picking");
    app.click("pick-all");

    let tree = app.tree();
    assert!(tree.contains("450 Mails ausgewählt"));
}

#[gpui_kit::test]
fn the_end_key_goes_past_the_rows_so_far(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = long_inbox(&world, cx);

    app.click(("mail", 450_u64));
    app.press("end");

    assert!(app.shows(("mail", 1_u64)));
}
