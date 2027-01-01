//! The spam filter in the app: saying spam and taking it back, the spam folder, the filter in
//! the settings and what happens to the learned words when an address goes.

use clove_core::{
    mail::{AccountId, FolderId, FolderRole, MessageKey},
    spam::Tally,
};
use clove_store::ListedFolder;
use clove_sync::SyncState;
use gpui_kit::TestAppContext;

use crate::{
    common::{App, World},
    reader::{arrives, open_inbox, pick, started},
};

const BODY: &str = "<p><a href=\"https://win.example\">Gewinn</a></p>\
    <img src=\"https://win.example/a.png\" width=\"200\">";

/// The app with one mail in its inbox, which is picked. With `junk` the address has a spam
/// folder.
fn setup<'a>(
    world: &World,
    cx: &'a mut TestAppContext,
    junk: bool,
) -> (App<'a>, MessageKey, Option<FolderId>) {
    let mut app = started(world, cx);
    let key = arrives(world, 1, Some(BODY));
    let mut store = world.mail_store();
    let listed = |name: &str, role| ListedFolder {
        name: name.to_owned(),
        role: Some(role),
        delimiter: Some("/".to_owned()),
        selectable: true,
    };
    let mut there = vec![listed("INBOX", FolderRole::Inbox)];
    there.extend(junk.then(|| listed("Junk", FolderRole::Spam)));
    store.set_folders(AccountId(1), &there).unwrap();
    let folders = store.folders(AccountId(1)).unwrap();
    let junk = folders.iter().find(|f| f.name == "Junk").map(|f| f.id);
    world.servers.tell(1, SyncState::FoldersChanged);
    app.settle();
    open_inbox(&mut app, world);
    pick(&mut app, key);
    (app, key, junk)
}

fn learned(world: &World) -> Tally {
    world.mail_store().learned().unwrap()
}

/// Opens the settings at the filter from the "File" menu.
fn open_filter(app: &mut App<'_>) {
    app.click("menu-file");
    for _ in 0..4 {
        app.press("down");
    }
    app.press("enter");
}

#[gpui_kit::test]
fn a_mail_said_to_be_spam_goes_to_the_spam_folder_and_can_come_back(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, junk) = setup(&world, cx, true);
    let junk = junk.unwrap();

    app.click("tool-spam");

    assert_eq!(world.mail_store().folder_mails(junk).unwrap().len(), 1);
    assert_eq!(learned(&world), Tally { spam: 1, good: 0 });
    assert!(app.shows("moved"));

    app.click("undo-move");

    assert_eq!(world.mail_store().inbox(i64::MAX).unwrap().len(), 1);
    assert_eq!(learned(&world), Tally::default());
}

#[gpui_kit::test]
fn without_a_spam_folder_the_mail_is_marked_and_the_key_takes_it_back(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, key, _) = setup(&world, cx, false);
    let row = ("mail", u64::try_from(key.0).unwrap());

    app.press("j");

    assert!(app.shows("spam-line"));
    assert!(app.label(row).contains("Sieht nach Spam aus"));

    app.click("not-spam");

    assert!(!app.shows("spam-line"));
    assert_eq!(learned(&world), Tally { spam: 0, good: 1 });
}

#[gpui_kit::test]
fn in_the_spam_folder_links_and_pictures_are_off(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, key, junk) = setup(&world, cx, true);
    let junk = u64::try_from(junk.unwrap().0).unwrap();
    assert!(app.shows("open-original"));
    app.click("tool-spam");

    app.click((gpui_kit::ElementId::from(("address", 1_u64)), "fold"));
    app.click(("folder", junk));
    pick(&mut app, key);

    assert!(app.shows("spam-line"));
    assert!(!app.shows("open-original"));

    app.click("not-spam");

    assert_eq!(world.mail_store().inbox(i64::MAX).unwrap().len(), 1);
}

#[gpui_kit::test]
fn turning_pictures_on_loads_none_for_what_looks_like_spam(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, _) = setup(&world, cx, false);
    app.press("j");

    app.press("ctrl-,");
    app.click("section-reading");
    app.click("settings-pictures");
    app.press("escape");

    assert!(app.shows("spam-line") && app.shows("pictures-line"));
    assert!(world.servers.pictures_asked.lock().unwrap().is_empty());
}

#[gpui_kit::test]
fn the_filter_learns_from_what_is_there_and_forgets_after_asking(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, junk) = setup(&world, cx, true);
    app.click("tool-spam");
    assert_eq!(
        world
            .mail_store()
            .folder_mails(junk.unwrap())
            .unwrap()
            .len(),
        1
    );
    world.mail_store().forget_learned(None).unwrap();

    open_filter(&mut app);
    assert!(app.shows("spam-learned") && !app.shows("spam-forget"));
    app.click("spam-learn");

    assert_eq!(learned(&world), Tally { spam: 1, good: 0 });
    app.click("spam-forget");
    assert_eq!(learned(&world).spam, 1, "one click only asks");
    app.click("spam-forget");

    assert_eq!(learned(&world), Tally::default());
    app.press("escape");
    app.click("nav-start");
    assert!(!app.shows("spam-learned"));
}

#[gpui_kit::test]
fn moving_spam_cannot_be_switched_on_before_enough_was_learned(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, _) = setup(&world, cx, true);
    open_filter(&mut app);

    app.click(("spam-move", 1_u64));

    assert!(!world.mail_store().moves_spam(AccountId(1)).unwrap());
}

#[gpui_kit::test]
fn what_was_learned_from_a_removed_address_stays_unless_asked(cx: &mut TestAppContext) {
    for (forget, left) in [(false, 1), (true, 0)] {
        let world = World::new();
        let (mut app, _, _) = setup(&world, cx, true);
        app.click("tool-spam");

        app.edit(1);
        app.click("account-remove");
        if forget {
            app.click("remove-learned");
        }
        app.click("remove-confirm");

        assert_eq!(learned(&world).spam, left);
    }
}
