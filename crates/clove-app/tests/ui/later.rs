//! Putting a mail aside: it leaves, waits on its own page and comes back, by itself, by
//! hand, on an answer and after a restart.

use std::time::Duration;

use clove_core::mail::{AccountId, Envelope, Flags, FolderRole, Mailbox, MessageKey};
use clove_store::{NewMessage, Snooze};
use gpui_kit::TestAppContext;
use jiff::Timestamp;

use crate::common::{App, World};
use crate::start::{important, line, started};

/// Puts the time of a waiting mail a minute ahead, so that the test does not have to count
/// through a day. Which time "tomorrow" is, the tests of the rules say.
fn come_soon(world: &World, key: i64) {
    let now = Timestamp::now().as_second();
    let soon = Snooze {
        until: now + 60,
        at: now,
    };
    let before = world.mail_store().set_snooze(MessageKey(key), Some(soon));
    assert!(before.unwrap().is_some_and(|before| before.until > now));
}

fn pass(app: &mut App<'_>, time: Duration) {
    app.cx.executor().advance_clock(time);
    app.settle();
}

fn waiting(world: &World) -> usize {
    let now = Timestamp::now().as_second();
    world.mail_store().snoozed(now).unwrap().len()
}

#[gpui_kit::test]
fn remind_tomorrow_takes_a_mail_away_until_then(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 120), important(2, 60)]);
    assert!(!app.shows("nav-later"));

    app.click("task-later");

    assert!(!app.shows(line(2)) && app.shows(line(1)) && app.shows("snoozed"));
    assert!(app.label("nav-later").ends_with(", 1"));
    app.click("nav-inbox");
    assert!(!app.shows(("mail", 2_u64)) && app.shows(("mail", 1_u64)));

    come_soon(&world, 2);
    pass(&mut app, Duration::from_mins(2));

    assert!(app.shows(("mail", 2_u64)) && !app.shows("nav-later"));
    app.click("nav-start");
    assert!(app.shows(line(2)));
}

#[gpui_kit::test]
fn putting_aside_can_be_taken_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60)]);
    app.click("task-later");

    app.click("undo-done");

    assert!(app.shows(line(1)) && !app.shows("nav-later"));
    assert_eq!(waiting(&world), 0);
}

#[gpui_kit::test]
fn the_page_of_waiting_mails_brings_one_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60)]);
    app.click("task-later");
    app.click("nav-later");
    assert!(app.shows("later-page") && app.label(("later", 1_u64)).starts_with("Max, Termin"));

    app.click(("bring-back", 1_u64));

    assert!(!app.shows(("later", 1_u64)) && app.shows("later-page"));
    app.click("nav-start");
    assert!(app.shows(line(1)) && !app.shows("nav-later"));
}

#[gpui_kit::test]
fn a_waiting_mail_is_still_waiting_after_a_restart_and_returns(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60)]);
    app.click("task-later");

    let mut next = world.start(cx);
    assert!(next.shows("nav-later") && !next.shows(line(1)));

    come_soon(&world, 1);
    pass(&mut next, Duration::from_mins(2));

    assert!(next.shows(line(1)) && !next.shows("nav-later"));
}

#[gpui_kit::test]
fn an_answer_brings_a_waiting_mail_back_at_once(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60)]);
    app.click("task-later");
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Inbox, "INBOX");
    let answer = NewMessage {
        uid: 2,
        envelope: Envelope {
            message_id: Some("<2@x>".to_owned()),
            in_reply_to: Some("<1@x>".to_owned()),
            from: Mailbox::new("Max", "max@example.org"),
            subject: "Re: Termin".to_owned(),
            received: Timestamp::now().as_second() + 60,
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    };
    store.save_messages(folder.unwrap().id, &[answer]).unwrap();

    // The answer is dated a minute ahead, as the clock of a server may be.
    pass(&mut app, Duration::from_mins(2));

    assert!(app.shows(line(1)) && !app.shows("nav-later"));
}

#[gpui_kit::test]
fn the_menu_offers_other_times_and_a_calendar(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 120), important(2, 60)]);

    // The last entry opens the calendar.
    app.click("task-later-more");
    app.press("up");
    app.press("enter");
    assert!(app.shows("day-grid"));

    app.press("escape");
    assert!(!app.shows("day-grid") && app.shows(line(2)));

    app.click("task-later-more");
    app.press("up");
    app.press("enter");
    app.press("down");
    app.press("enter");

    assert!(!app.shows("day-grid") && !app.shows(line(2)));
    assert_eq!(waiting(&world), 1);
}
