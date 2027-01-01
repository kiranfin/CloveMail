//! The reader beside the list: fetching what is missing, what stays blocked and the way to
//! the original.

use std::{fs, path::Path};

use clove_core::{
    TextSize,
    mail::{AccountId, Body, Envelope, Flags, FolderRole, Mailbox, MessageKey},
};
use clove_store::{MailStore, NewMessage};
use clove_sync::{ConnectError, SyncState};
use gpui_kit::TestAppContext;

use crate::common::{App, World};

const NEWSLETTER: &str = "<style>p{color:red}</style><p>Hallo</p>\
    <img src=\"https://tracker.example/pixel.png\" alt=\"Angebot\" width=\"200\">\
    <script>steal()</script>";

fn add(app: &mut App<'_>, address: &str) {
    app.click("add-address");
    app.type_into("account-address", address);
    app.type_into("account-password", "secret");
    app.click("account-save");
}

/// Puts one mail into the inbox of the first account and returns its key.
pub fn arrives(world: &World, uid: u32, html: Option<&str>) -> MessageKey {
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), FolderRole::Inbox, "INBOX");
    let new = NewMessage {
        uid,
        envelope: Envelope {
            from: Mailbox::new("Stadtwerke", "post@example.org"),
            subject: "Abrechnung".to_owned(),
            received: i64::from(uid),
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    };
    let keys = store.save_messages(folder.unwrap().id, &[new]).unwrap();
    let key = keys[0].unwrap();
    if let Some(html) = html {
        save(&mut store, key, html);
    }
    key
}

fn save(store: &mut MailStore, key: MessageKey, html: &str) {
    let body = Body {
        html: Some(html.to_owned()),
        ..Body::default()
    };
    store.save_body(key, &body, &[], "").unwrap();
}

/// The app with an address whose inbox is listed.
pub fn started<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    add(&mut app, "jo@gmx.de");
    app
}

pub fn open_inbox(app: &mut App<'_>, world: &World) {
    world.servers.tell(1, SyncState::UpToDate { mails: 1 });
    app.settle();
    app.click("nav-inbox");
}

pub fn pick(app: &mut App<'_>, key: MessageKey) {
    app.click(("mail", u64::try_from(key.0).unwrap()));
}

#[gpui_kit::test]
fn a_saved_mail_is_shown_without_asking_the_server(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, Some("<p>Hallo</p>"));
    open_inbox(&mut app, &world);

    pick(&mut app, key);

    assert!(app.shows("reader-mail") && app.shows("open-original"));
    assert!(!app.shows("pictures-line"));
    assert_eq!(world.servers.loads.lock().unwrap().len(), 0);
}

#[gpui_kit::test]
fn a_mail_can_be_shown_light_in_a_dark_scheme_until_the_next_one(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let first = arrives(&world, 1, Some("<p>Hallo</p>"));
    let second = arrives(&world, 2, Some("<p>Noch eine</p>"));
    open_inbox(&mut app, &world);

    pick(&mut app, first);
    assert!(app.label("mail-light").contains("hellem"));
    app.click("mail-light");
    assert!(app.label("mail-light").contains("abdunkeln"));

    pick(&mut app, second);
    assert!(app.label("mail-light").contains("hellem"));
}

#[gpui_kit::test]
fn a_light_scheme_offers_no_light_switch(cx: &mut TestAppContext) {
    let world = World::new();
    world.seed_settings(r#"{"appearance": {"scheme": "Hell"}}"#);
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, Some("<p>Hallo</p>"));
    open_inbox(&mut app, &world);

    pick(&mut app, key);

    assert!(app.shows("reader-mail") && !app.shows("mail-light"));
}

#[gpui_kit::test]
fn a_mail_without_content_is_fetched_when_it_is_opened(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, None);
    let store = std::sync::Mutex::new(world.mail_store());
    *world.servers.delivers.lock().unwrap() = Some(Box::new(move |key| {
        save(&mut store.lock().unwrap(), key, "<p>Da</p>");
    }));
    *world.servers.load_fails.lock().unwrap() = Some(ConnectError::Lost.into());
    open_inbox(&mut app, &world);

    pick(&mut app, key);
    assert!(app.shows("reader-failed") && !app.shows("reader-mail"));

    *world.servers.load_fails.lock().unwrap() = None;
    app.click("reader-again");

    assert!(app.shows("reader-mail"));
    assert_eq!(*world.servers.loads.lock().unwrap(), [(1, key.0); 2]);
}

#[gpui_kit::test]
fn pictures_from_the_web_are_asked_for_only_after_the_click(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, Some(NEWSLETTER));
    open_inbox(&mut app, &world);

    pick(&mut app, key);
    assert!(app.shows("pictures-line"));
    assert_eq!(world.servers.pictures_asked.lock().unwrap().len(), 0);

    app.click("load-pictures");

    let asked = world.servers.pictures_asked.lock().unwrap().clone();
    assert_eq!(asked, [["https://tracker.example/pixel.png"]]);
    assert!(!app.shows("pictures-line"));
}

#[gpui_kit::test]
fn the_original_is_written_cleaned_and_gone_at_the_next_start(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, Some(NEWSLETTER));
    open_inbox(&mut app, &world);
    pick(&mut app, key);

    app.click("open-original");

    let file = world.originals().join(format!("mail-{}.html", key.0));
    let written = fs::read_to_string(&file).unwrap();
    assert!(written.contains("Hallo") && written.contains("color:red"));
    assert!(!written.contains("tracker.example") && !written.contains("steal"));
    drop(app);
    world.start(cx);
    assert!(!Path::new(&file).exists());
}

#[gpui_kit::test]
fn every_made_up_mail_opens_without_asking_for_anything(cx: &mut TestAppContext) {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../clove-core/tests/fixtures/mail");
    let world = World::new();
    let mut app = started(&world, cx);
    let keys: Vec<_> = fs::read_dir(fixtures)
        .unwrap()
        .zip(1..)
        .map(|(file, uid)| {
            let html = fs::read_to_string(file.unwrap().path()).unwrap();
            arrives(&world, uid, Some(&html))
        })
        .collect();
    open_inbox(&mut app, &world);

    // The newest is on top. The arrow key reaches the rows the list has not drawn yet.
    pick(&mut app, keys[keys.len() - 1]);
    for key in keys.iter().rev().skip(1) {
        app.press("down");
        assert!(app.shows("reader-mail"), "{key:?}");
    }
    assert!(app.shows(("mail", u64::try_from(keys[0].0).unwrap())));

    assert_eq!(world.servers.pictures_asked.lock().unwrap().len(), 0);
}

#[gpui_kit::test]
fn narrowing_to_another_address_closes_the_mail(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    add(&mut app, "jo@web.de");
    let key = arrives(&world, 1, Some("<p>Hallo</p>"));
    open_inbox(&mut app, &world);
    pick(&mut app, key);

    app.click(("address", 2_u64));

    assert!(!app.shows("reader-mail"));
}

#[gpui_kit::test]
fn ctrl_and_plus_make_the_text_of_a_mail_larger_and_ctrl_0_takes_it_back(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, Some("<p>Hallo</p>"));
    open_inbox(&mut app, &world);
    pick(&mut app, key);
    let usual = app.height("reader-mail");

    app.press("ctrl-+");
    app.press("ctrl-=");

    assert!(app.height("reader-mail") > usual);
    assert_eq!(
        app.settings().mail_text,
        TextSize::default().bigger().bigger()
    );
    app.press("ctrl--");
    assert_eq!(app.settings().mail_text, TextSize::default().bigger());
    app.press("ctrl-0");
    assert_eq!(app.settings().mail_text, TextSize::default());
    assert!((app.height("reader-mail") - usual).abs() < 0.5);
}
