//! The start page: each of its states and everything that can be done on it.

use std::time::Duration;

use clove_core::mail::{AccountId, Body, Envelope, Flags, FolderRole, Mailbox, ReplyHeaders};
use clove_store::NewMessage;
use clove_sync::{ConnectError, SyncState};
use gpui_kit::TestAppContext;
use jiff::{Timestamp, tz::TimeZone};

use crate::common::{App, World};

/// A mail that came `ago` seconds ago; a starred one is important whatever it says.
pub struct Arrives {
    pub uid: u32,
    pub subject: &'static str,
    pub ago: i64,
    pub starred: bool,
}

pub fn important(uid: u32, ago: i64) -> Arrives {
    Arrives {
        uid,
        subject: "Termin",
        ago,
        starred: true,
    }
}

fn add(app: &mut App<'_>) {
    app.click("add-address");
    app.type_into("account-address", "jo@gmx.de");
    app.type_into("account-password", "secret");
    app.click("account-save");
}

/// Puts mails into the inbox and judges them, as the sync would. The key of a mail in a
/// new database is its place in the order.
pub fn arrive(world: &World, mails: &[Arrives]) {
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Inbox, "INBOX");
    let folder = folder.unwrap().id;
    let now = Timestamp::now().as_second();
    for mail in mails {
        let new = NewMessage {
            uid: mail.uid,
            envelope: Envelope {
                message_id: Some(format!("<{}@x>", mail.uid)),
                from: Mailbox::new("Max", "max@example.org"),
                subject: mail.subject.to_owned(),
                received: now - mail.ago,
                ..Envelope::default()
            },
            flags: Flags {
                flagged: mail.starred,
                ..Flags::default()
            },
            preview: "Bis Montag?".to_owned(),
        };
        let keys = store.save_messages(folder, &[new]).unwrap();
        let body = Body {
            text: Some("Bis Montag?".to_owned()),
            headers: Some(ReplyHeaders::default()),
            ..Body::default()
        };
        store.save_body(keys[0].unwrap(), &body, &[], "").unwrap();
    }
    store
        .judge_waiting(&TimeZone::system(), Duration::from_secs(10))
        .unwrap();
}

/// The start page of one address that is up to date and has these mails.
pub fn started<'a>(world: &World, cx: &'a mut TestAppContext, mails: &[Arrives]) -> App<'a> {
    let mut app = world.start(cx);
    add(&mut app);
    arrive(world, mails);
    fetched(&mut app, world);
    app
}

pub fn fetched(app: &mut App<'_>, world: &World) {
    world.servers.tell(1, SyncState::UpToDate { mails: 1 });
    app.settle();
}

pub fn line(key: u64) -> (&'static str, u64) {
    ("task", key)
}

#[gpui_kit::test]
fn the_first_fetch_is_said_and_then_that_nothing_waits(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    assert!(app.shows("start-first") && app.shows("start-sync"));

    fetched(&mut app, &world);

    assert!(app.shows("start-nothing") && !app.shows("start-sync"));
    assert!(!app.shows("can-wait"));
}

#[gpui_kit::test]
fn an_address_that_was_never_reached_is_no_good_news(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);

    world
        .servers
        .tell(1, SyncState::Failed(ConnectError::Lost.into()));
    app.settle();

    assert!(app.shows("start-unfetched") && !app.shows("start-nothing"));
}

#[gpui_kit::test]
fn without_a_connection_the_mails_stay_and_their_age_is_said(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60)]);

    world
        .servers
        .tell(1, SyncState::Failed(ConnectError::Lost.into()));
    app.settle();

    assert!(app.shows(line(1)) && app.shows("start-sync"));
}

#[gpui_kit::test]
fn an_expired_login_is_said_above_the_page(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60)]);

    world
        .servers
        .tell(1, SyncState::Failed(ConnectError::Expired.into()));
    app.settle();

    assert!(app.shows(("login-expired", 1_u64)) && app.shows(line(1)));
    assert!(!app.shows("start-sync"), "it is said once");
}

#[gpui_kit::test]
fn important_mails_are_listed_with_the_first_one_open(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 120), important(2, 60)]);

    assert!(app.label(line(2)).starts_with("Max: Termin"));
    assert!(app.top(line(2)) < app.top(line(1)), "the newest first");
    assert!(app.shows("task-read") && app.shows("task-reply"));
    assert!(app.height(line(2)) > app.height(line(1)));

    app.click(line(1));
    assert!(app.height(line(1)) > app.height(line(2)));
}

#[gpui_kit::test]
fn more_than_seven_lines_are_asked_for(cx: &mut TestAppContext) {
    let world = World::new();
    let mails: Vec<_> = (1..=9).map(|n| important(n, i64::from(100 - n))).collect();
    let mut app = started(&world, cx, &mails);
    assert!(app.shows(line(3)) && !app.shows(line(2)));

    app.click("start-all");

    assert!(app.shows(line(2)) && app.shows(line(1)));
}

#[gpui_kit::test]
fn read_mail_opens_it_in_the_inbox(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 120), important(2, 60)]);
    app.click(line(1));

    app.click("task-read");

    assert!(app.shows("inbox-page") && !app.shows("start-page"));
    assert!(app.shows("tool-reply"));
    app.click("nav-start");
    assert!(app.shows(line(1)), "reading alone is not enough");
}

#[gpui_kit::test]
fn reply_opens_the_composer(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 60)]);

    app.click("task-reply");

    assert!(app.shows("composer") && app.shows("remove-quote"));
}

#[gpui_kit::test]
fn a_ticked_off_mail_leaves_and_can_be_brought_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 120), important(2, 60)]);

    app.click(("done", 2_u64));
    assert!(!app.shows(line(2)) && app.shows(line(1)) && app.shows("task-read"));
    assert!(app.shows("ticked"));

    app.click("undo-done");
    assert!(app.shows(line(2)) && !app.shows("ticked"));
}

#[gpui_kit::test]
fn arrows_move_enter_reads_and_space_ticks_off(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx, &[important(1, 120), important(2, 60)]);
    app.click("nav-start");

    app.press("down");
    assert!(app.height(line(1)) > app.height(line(2)));
    app.press("space");
    assert!(!app.shows(line(1)));
    app.press("ctrl-z");
    assert!(app.shows(line(1)));

    app.press("home");
    app.press("enter");
    assert!(app.shows("inbox-page"));
}

#[gpui_kit::test]
fn a_new_code_can_be_copied_and_goes_after_half_an_hour(cx: &mut TestAppContext) {
    let world = World::new();
    let code = Arrives {
        uid: 1,
        subject: "Dein Anmeldecode: 482913",
        ago: 60,
        starred: false,
    };
    let mut app = started(&world, cx, &[code]);
    assert!(app.shows(("code", 1_u64)));

    app.click(("copy-code", 1_u64));
    let copied = app.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("482913"));

    app.cx.executor().advance_clock(Duration::from_mins(30));
    app.settle();
    assert!(!app.shows(("code", 1_u64)));
}

#[gpui_kit::test]
fn what_can_wait_is_counted_by_kind_and_leads_to_its_list(cx: &mut TestAppContext) {
    let world = World::new();
    let plain = |uid, subject| Arrives {
        uid,
        subject,
        ago: 60,
        starred: false,
    };
    let mails = [plain(1, "Hallo"), plain(2, "Deine Bestellung")];
    let mut app = started(&world, cx, &mails);
    let (personal, orders) = (("waiting", 1_u64), ("waiting", 2_u64));
    assert!(app.label(personal).ends_with(", 1") && app.shows(orders));

    app.click(orders);

    assert!(app.shows("inbox-page"));
    assert!(app.shows(("mail", 2_u64)) && !app.shows(("mail", 1_u64)));
    // Reading takes it off the count, not out of the list it was counted in.
    app.click(("mail", 2_u64));
    assert!(app.shows(("mail", 2_u64)));
    app.click("nav-start");
    assert!(!app.shows(orders) && app.shows(personal));

    app.click("nav-inbox");
    assert!(app.shows(("mail", 1_u64)) && app.shows(("mail", 2_u64)));
}
