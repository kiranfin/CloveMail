//! Adding an address, changing its password and removing it.

use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

use clove_core::mail::AccountId;
use clove_mobile::nav::{Page, Step};
use clove_sync::{ConnectError, SyncError, SyncEvent, SyncState};
use gpui_kit::TestAppContext;

use crate::app::App;

const ADDRESS: &str = "jo@gmx.de";
const PASSWORD: &str = "zitronenfalter";

/// From the start page to the password of a new address.
fn to_password(app: &mut App<'_>) {
    app.click("first-address");
    app.type_into("ask-address", ADDRESS);
    app.click("setup-next");
}

#[gpui_kit::test]
fn an_address_is_added_and_named(cx: &mut TestAppContext) {
    let mut app = App::empty(cx);
    to_password(&mut app);
    assert_eq!(app.page(), Page::Setup(Step::Password));

    app.type_into("ask-password", PASSWORD);
    app.click("setup-next");
    assert_eq!(app.page(), Page::Setup(Step::Name));
    app.type_into("ask-name", "Privat");
    app.click("setup-next");

    assert_eq!(app.page(), Page::Inbox(None));
    let accounts = app.store().accounts().expect("read");
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].settings.name, "Privat");
    assert_eq!(accounts[0].settings.server.host, "imap.gmx.net");
    assert_eq!(app.servers.password_of(ADDRESS).as_deref(), Some(PASSWORD));
}

#[gpui_kit::test]
fn a_rejected_password_is_said_and_nothing_is_saved(cx: &mut TestAppContext) {
    let mut app = App::empty(cx);
    *app.servers.answer.lock().expect("no panic") = Err(ConnectError::Rejected);
    to_password(&mut app);

    app.type_into("ask-password", PASSWORD);
    app.click("setup-next");

    assert_eq!(app.page(), Page::Setup(Step::Password));
    assert_eq!(app.store().accounts().expect("read"), []);
    assert_eq!(app.servers.password_of(ADDRESS), None);
}

#[gpui_kit::test]
fn an_address_that_needs_microsoft_is_turned_away(cx: &mut TestAppContext) {
    let mut app = App::empty(cx);
    app.click("first-address");
    app.type_into("ask-address", "jo@outlook.com");

    app.click("setup-next");

    assert_eq!(app.page(), Page::Setup(Step::Address));
}

#[gpui_kit::test]
fn a_stopped_address_says_so_and_leads_to_its_password(cx: &mut TestAppContext) {
    let mut app = App::with_mails(cx);
    app.click("dock-inbox");

    app.servers.tell(SyncEvent {
        account: AccountId(1),
        state: SyncState::Failed(SyncError::Connect(ConnectError::Rejected)),
    });
    app.settle();
    app.click(("status", 1_usize));

    assert_eq!(app.page(), Page::Setup(Step::Password));
}

#[gpui_kit::test]
fn a_removed_address_takes_its_mails_with_it(cx: &mut TestAppContext) {
    let mut app = App::with_mails(cx);
    app.click("dock-inbox");
    app.click("open-side");
    app.rest_on(("side-address", 1_usize));

    app.click("sheet-remove");
    app.click("sheet-confirm");

    assert_eq!(app.store().accounts().expect("read").len(), 2);
    assert_eq!(
        app.store()
            .message(clove_core::mail::MessageKey(2))
            .expect("read"),
        None
    );
}

/// Collects what is logged.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("no panic").extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[gpui_kit::test]
fn the_log_holds_no_address_and_no_password(cx: &mut TestAppContext) {
    let log = Log::default();
    let writer = log.clone();
    let listening = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let _listening = tracing::subscriber::set_default(listening);
    let mut app = App::empty(cx);
    *app.servers.answer.lock().expect("no panic") = Err(ConnectError::Rejected);
    to_password(&mut app);
    app.type_into("ask-password", PASSWORD);
    app.click("setup-next");

    let written = String::from_utf8_lossy(&log.0.lock().expect("no panic")).into_owned();

    assert!(written.contains("no login"), "{written}");
    assert!(!written.contains(ADDRESS), "{written}");
    assert!(!written.contains(PASSWORD), "{written}");
}
