//! Sending: what is asked first, the countdown with its way back, the outbox with each
//! state of a mail, and quitting while one has not gone out.

use std::time::Duration;

use clove_core::compose::{DraftId, Event, Failure, State};
use gpui_kit::{TestAppContext, test::TestWindowExt as _};

use crate::common::{App, World};

const ID: DraftId = DraftId(1);
/// Past any time a mail could be due.
const LATER: i64 = i64::MAX / 2;

fn add(app: &mut App<'_>, address: &str) {
    app.click("add-address");
    app.type_into("account-address", address);
    app.type_into("account-password", "secret");
    app.click("account-save");
}

fn writing<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    app.click("new-mail");
    app.type_into("compose-to", "max@example.org,");
    app.type_into("compose-subject", "Holiday");
    app.type_into("compose-text", "See you");
    app
}

/// A mail that has just been sent off and waits for its time.
pub fn waiting<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = writing(world, cx);
    app.click("tool-send");
    app
}

fn later(app: &mut App<'_>, seconds: u64) {
    app.cx
        .executor()
        .advance_clock(Duration::from_secs(seconds));
    app.settle();
}

pub fn state(world: &World) -> Option<State> {
    let mail = world.mail_store().outbox_mail(ID).unwrap();
    mail.map(|mail| mail.state)
}

/// What the sync would do to the mail, followed by the next look of the window.
fn sync(world: &World, app: &mut App<'_>, events: &[Event]) {
    let mut store = world.mail_store();
    for &event in events {
        assert!(store.move_mail(ID, event, LATER).unwrap().is_some());
    }
    later(app, 4);
}

fn sends(world: &World) -> usize {
    *world.servers.sends.lock().unwrap()
}

/// A click that closes the window, so that nothing of it can be looked at afterwards.
pub fn last_click(app: &mut App<'_>, id: &'static str) {
    app.cx.update(|window, cx| window.click(id, cx));
}

pub fn closed(app: &mut App<'_>) -> bool {
    app.cx.run_until_parked();
    app.cx.cx.windows().is_empty()
}

/// The seconds the card of a waiting mail shows.
fn seconds(tree: &str) -> String {
    let after = tree.split("Wird gesendet in ").nth(1).unwrap_or_default();
    after.chars().take_while(char::is_ascii_digit).collect()
}

#[gpui_kit::test]
fn a_sent_mail_waits_with_a_countdown_and_leaves_the_drafts(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = waiting(&world, cx);

    assert!(!app.shows("composer"));
    assert!(matches!(state(&world), Some(State::Waiting { .. })));
    assert_eq!(world.mail_store().drafts().unwrap(), []);
    assert_eq!(sends(&world), 1);
    assert!(app.shows("undo-send"));
    let before = app.label("leaving");
    let counting = app.tree();
    assert!(counting.contains("Wird gesendet in "), "{counting}");
    later(&mut app, 3);
    assert_ne!(
        seconds(&app.tree()),
        seconds(&counting),
        "the seconds count down"
    );
    assert_eq!(app.label("leaving"), before, "and are said once");

    sync(&world, &mut app, &[Event::Start]);
    assert!(!app.shows("undo-send"));
    assert_eq!(app.label("leaving"), "Wird gesendet …");

    sync(&world, &mut app, &[Event::Accepted]);
    assert_eq!(app.label("draft-note"), "Gesendet.");
    assert!(app.shows("nav-inbox"));
    assert!(!app.shows("nav-outbox"));

    world.mail_store().settle(ID).unwrap();
    later(&mut app, 4);
    assert_eq!(world.mail_store().draft(ID).unwrap(), None, "cleared away");
}

#[gpui_kit::test]
fn undo_brings_the_composer_back_as_it_was(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);
    app.click("show-copies");
    app.type_into("compose-bcc", "secret@example.org");
    app.click("compose-text");
    app.press("home");
    app.press("ctrl-enter");
    assert!(!app.shows("composer"));
    let sent = world.mail_store().draft(ID).unwrap().unwrap();

    app.click("undo-send");

    assert!(app.shows("composer"));
    assert_eq!(state(&world), Some(State::Draft));
    assert_eq!(world.mail_store().draft(ID).unwrap().unwrap(), sent);
    app.cx.simulate_input("Ah. ");
    later(&mut app, 2);
    let text = world.mail_store().draft(ID).unwrap().unwrap().text;
    assert_eq!(text, "Ah. See you", "the cursor is where it was");
}

#[gpui_kit::test]
fn one_question_comes_before_a_mail_without_subject_and_file(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);
    app.replace("compose-subject", " ");
    app.type_into("compose-text", ", see the attached plan");

    app.click("tool-send");
    assert!(app.shows("send-yes"));
    app.click("send-no");
    assert!(app.shows("composer"));
    assert_eq!(state(&world), None);

    app.click("tool-send");
    app.click("send-yes");
    assert!(matches!(state(&world), Some(State::Waiting { .. })));
}

#[gpui_kit::test]
fn a_mail_without_a_usable_recipient_stays(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    app.click("new-mail");
    app.type_into("compose-subject", "Hi");

    app.click("tool-send");
    assert_eq!(
        app.label("draft-note"),
        "Die Mail braucht mindestens einen Empfänger."
    );
    app.type_into("compose-to", "kim@ex");
    app.click("tool-send");

    assert_eq!(
        app.label("draft-note"),
        "Eine Empfängeradresse ist nicht vollständig."
    );
    assert!(app.shows("composer"));
    assert_eq!(sends(&world), 0);
}

#[gpui_kit::test]
fn an_address_without_a_server_for_sending_cannot_send(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    app.click("add-address");
    app.type_into("account-address", "jo@example.org");
    app.type_into("account-password", "secret");
    app.type_into("account-host", "imap.example.org");
    app.click("account-save");
    app.click("new-mail");
    app.type_into("compose-to", "max@example.org");
    app.type_into("compose-subject", "Hi");

    app.click("tool-send");

    assert_eq!(
        app.label("draft-note"),
        "Für diese Adresse ist kein Server zum Senden eingetragen."
    );
    assert!(app.shows("composer"));
}

#[gpui_kit::test]
fn without_time_to_take_it_back_there_is_no_countdown(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_settings(r#"{"undo":"Off"}"#);
    let mut app = waiting(&world, cx);

    assert!(!app.shows("undo-send"));
    assert_eq!(app.label("leaving"), "Wird gesendet …");
}

#[gpui_kit::test]
fn a_refused_mail_stays_in_the_outbox_until_the_user_decides(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = waiting(&world, cx);

    sync(
        &world,
        &mut app,
        &[Event::Start, Event::Refused(Failure::Login)],
    );
    assert!(app.shows("not-sent"));
    app.click("show-outbox");
    assert!(app.shows(("outgoing", 1_u64)));
    assert!(!app.shows("not-sent"));

    app.click(("send-again", 1_u64));
    assert!(matches!(state(&world), Some(State::Waiting { .. })));
    assert_eq!(sends(&world), 2);

    sync(
        &world,
        &mut app,
        &[Event::Start, Event::Refused(Failure::Refused)],
    );
    app.click(("edit-mail", 1_u64));
    assert!(app.shows("composer"));
    assert_eq!(state(&world), Some(State::Draft));
}

#[gpui_kit::test]
fn a_toast_that_stays_does_not_cover_the_buttons_of_a_composer(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = waiting(&world, cx);
    let refused = [Event::Start, Event::Refused(Failure::Login)];
    sync(&world, &mut app, &refused);

    app.click("new-mail");

    let toast_ends = app.top("not-sent") + app.height("not-sent");
    assert!(toast_ends <= app.top("format-preview"));
}

#[gpui_kit::test]
fn a_mail_that_may_have_arrived_is_asked_about_and_never_sent_by_itself(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = waiting(&world, cx);
    sync(&world, &mut app, &[Event::Start, Event::NoAnswer]);
    assert!(!app.shows("not-sent"), "the sent folder is looked at first");

    world.mail_store().settle(ID).unwrap();
    later(&mut app, 4);
    assert!(app.shows("not-sent"));
    later(&mut app, 3600);

    assert_eq!(state(&world), Some(State::Unknown));
    assert_eq!(sends(&world), 1);
    app.click("nav-outbox");
    assert!(app.shows(("send-again", 1_u64)));
}

#[gpui_kit::test]
fn recipients_a_server_did_not_take_are_named(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = waiting(&world, cx);
    let refused = ["max@example.org".to_owned()];
    world.mail_store().note_refused(ID, &refused).unwrap();

    sync(&world, &mut app, &[Event::Start, Event::Accepted]);

    assert!(app.label("refused").ends_with("max@example.org"));
    app.click("refused-close");
    assert!(!app.shows("refused"));
}

#[gpui_kit::test]
fn mails_held_back_at_the_start_are_said_and_found_in_the_drafts(cx: &mut TestAppContext) {
    let world = World::new();
    *world.servers.held_back.lock().unwrap() = 1;
    let mut app = world.start(cx);

    assert!(app.shows("recovered"));
    app.click("show-drafts");

    assert!(app.shows("drafts-page"));
    assert!(!app.shows("recovered"));
}

#[gpui_kit::test]
fn quitting_with_a_waiting_mail_can_keep_it_as_a_draft(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = waiting(&world, cx);

    assert!(!app.cx.simulate_close());
    app.settle();
    last_click(&mut app, "quit-keep");

    assert_eq!(state(&world), Some(State::Draft));
    assert!(closed(&mut app));
}

#[gpui_kit::test]
fn quitting_can_send_first_and_closes_once_the_mail_is_out(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = waiting(&world, cx);
    assert!(!app.cx.simulate_close());
    app.settle();

    app.click("quit-send");
    assert_eq!(sends(&world), 2);
    assert!(app.shows("quit-anyway"));
    let mut store = world.mail_store();
    store.move_mail(ID, Event::Start, LATER).unwrap();
    store.move_mail(ID, Event::Accepted, LATER).unwrap();
    app.cx.executor().advance_clock(Duration::from_secs(1));

    assert!(closed(&mut app));
}

#[gpui_kit::test]
fn quitting_stays_open_if_the_mail_did_not_go_out(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = waiting(&world, cx);
    assert!(!app.cx.simulate_close());
    app.settle();
    app.click("quit-send");

    sync(&world, &mut app, &[Event::Start, Event::NotTaken]);

    assert!(!app.shows("quit-anyway"));
    assert!(app.shows("outbox-page"));
    assert!(matches!(state(&world), Some(State::Waiting { .. })));
}

#[gpui_kit::test]
fn a_window_with_nothing_on_its_way_closes_at_once(cx: &mut TestAppContext) {
    let world = World::new();
    let app = writing(&world, cx);

    assert!(app.cx.simulate_close());
}
