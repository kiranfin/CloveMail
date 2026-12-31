//! The messages of Windows: what the test platform got, and what a click on one does.

use gpui_kit::{SystemNotification, SystemNotificationResponse, TestAppContext};

use crate::{
    common::{App, World},
    start::{Arrives, arrive, fetched, important},
};

/// The app after the first fetch, which found one mail.
fn read_once<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click("add-address");
    app.type_into("account-address", "jo@gmx.de");
    app.type_into("account-password", "secret");
    app.click("account-save");
    arrive(world, &[important(1, 60)]);
    // What the sync does at the end of the first fetch.
    let mut store = world.mail_store();
    let inbox = store.folder(
        clove_core::mail::AccountId(1),
        clove_core::mail::FolderRole::Inbox,
        "INBOX",
    );
    store.awaiting_rules(inbox.unwrap().id).unwrap();
    fetched(&mut app, world);
    app
}

/// New mails, seen to by the rules, and the word of the sync that it is done.
fn come(app: &mut App<'_>, world: &World, mails: &[Arrives]) {
    arrive(world, mails);
    let mut store = world.mail_store();
    for mail in mails {
        let key = clove_core::mail::MessageKey(i64::from(mail.uid));
        store.run_rules(key, &[], 0).unwrap();
    }
    fetched(app, world);
}

fn shown(app: &App<'_>) -> Vec<SystemNotification> {
    app.cx.delivered_system_notifications()
}

fn answer(app: &mut App<'_>, tag: &str, button: Option<&'static str>) {
    app.cx
        .simulate_system_notification_response(SystemNotificationResponse {
            tag: tag.to_owned().into(),
            action_id: button.map(Into::into),
        });
    app.settle();
}

fn seen(world: &World, key: i64) -> bool {
    let key = clove_core::mail::MessageKey(key);
    let mail = world.mail_store().message(key).unwrap();
    mail.unwrap().flags.seen
}

#[gpui_kit::test]
fn a_new_important_mail_is_told_and_those_of_the_first_fetch_are_not(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = read_once(&world, cx);
    assert_eq!(shown(&app), []);

    come(&mut app, &world, &[important(2, 30)]);

    let told = shown(&app);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].tag, "mail-2");
    assert_eq!(
        (told[0].title.as_ref(), told[0].body.as_ref()),
        ("Max", "Termin")
    );
    assert_eq!(told[0].actions.len(), 2);
}

#[gpui_kit::test]
fn a_hidden_content_names_only_the_own_address(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_settings(r#"{"notifications":{"hide_content":true}}"#);
    let mut app = read_once(&world, cx);

    come(&mut app, &world, &[important(2, 30)]);

    let told = shown(&app);
    assert_eq!(
        (told[0].title.as_ref(), told[0].body.as_ref()),
        ("Neue wichtige Mail", "jo@gmx.de")
    );
}

#[gpui_kit::test]
fn many_at_once_are_one_message_and_a_click_on_it_shows_the_start_page(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = read_once(&world, cx);
    app.press("ctrl-,");

    let mails: Vec<_> = (2..=5).map(|uid| important(uid, 30)).collect();
    come(&mut app, &world, &mails);

    let told = shown(&app);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].title.as_ref(), "4 neue wichtige Mails");
    answer(&mut app, "mails-1", None);
    assert!(app.shows("start-page"));
}

#[gpui_kit::test]
fn a_click_opens_the_mail(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = read_once(&world, cx);
    come(&mut app, &world, &[important(2, 30)]);

    answer(&mut app, "mail-2", None);

    assert!(!app.shows("start-page") && app.shows(("mail", 2_u64)));
}

#[gpui_kit::test]
fn the_buttons_mark_as_read_and_archive(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = read_once(&world, cx);
    come(&mut app, &world, &[important(2, 30), important(3, 20)]);

    answer(&mut app, "mail-2", Some("read"));
    answer(&mut app, "mail-3", Some("archive"));

    assert!(seen(&world, 2));
    assert!(app.shows(("task", 2_u64)) && !app.shows(("task", 3_u64)));
}

#[gpui_kit::test]
fn a_mail_read_elsewhere_takes_its_message_away(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = read_once(&world, cx);
    come(&mut app, &world, &[important(2, 30)]);

    let key = clove_core::mail::MessageKey(2);
    let read = clove_core::mail::Action::SetSeen(true);
    world.mail_store().apply(key, read).unwrap();
    fetched(&mut app, &world);

    assert_eq!(shown(&app), []);
}

#[gpui_kit::test]
fn the_settings_say_which_mails_are_told_and_when_not(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = read_once(&world, cx);
    app.press("ctrl-,");
    app.click("section-notify");

    app.click(("notify-for", 2_usize));
    app.click("notify-hide");
    app.click(("notify-address", 1_u64));
    app.click("notify-quiet");
    app.click(("notify-day", 0_usize));

    let chosen = world.saved_settings().notifications;
    assert_eq!(chosen.for_mails, clove_core::notify::NotifyFor::Nothing);
    assert!(chosen.hide_content && chosen.quiet.on && !chosen.quiet.days[0]);
    assert_eq!(chosen.muted, [1]);

    app.click("notify-from");
    app.press("down");
    app.press("enter");
    assert_eq!(world.saved_settings().notifications.quiet.from, 23);

    come(&mut app, &world, &[important(2, 30)]);
    assert_eq!(shown(&app), []);
    // Without a message of Windows the app says it to a screen reader itself.
    assert!(app.tree().contains("Eine neue Mail"));
}
