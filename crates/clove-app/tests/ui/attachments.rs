//! Files in both directions: attaching, forwarding, opening and the drafts of other devices.

use std::fs;

use clove_core::mail::{
    AccountId, Attachment, Body, Envelope, Flags, FolderRole, Mailbox, MessageKey, ReplyHeaders,
};
use clove_store::{NewMessage, SavedDraft};
use clove_sync::{SyncError, SyncState};
use gpui_kit::{
    ClipboardItem, FileDropEvent, Image, ImageFormat, InputEvent as _, TestAppContext,
    test::TestWindowExt as _,
};

use crate::common::{App, World};

fn add(app: &mut App<'_>) {
    app.click("add-address");
    app.type_into("account-address", "jo@gmx.de");
    app.type_into("account-password", "secret");
    app.click("account-save");
}

fn writing<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    add(&mut app);
    app.press("ctrl-n");
    app
}

fn drafts(world: &World) -> Vec<SavedDraft> {
    world.mail_store().drafts().unwrap()
}

fn names(world: &World) -> Vec<String> {
    let all = drafts(world).into_iter();
    all.flat_map(|one| one.draft.files)
        .map(|file| file.name)
        .collect()
}

fn attach(app: &mut App<'_>, paths: Vec<std::path::PathBuf>) {
    app.click("tool-attach");
    app.cx.simulate_path_prompt_response(|_| Some(paths));
    app.settle();
}

/// A mail in `role` of the first address with one file.
fn arrives(world: &World, role: FolderRole, name: &str) -> MessageKey {
    let mut store = world.mail_store();
    let folder = store.folder(AccountId(1), role, "Folder").unwrap();
    let new = NewMessage {
        uid: 4,
        envelope: Envelope {
            from: Mailbox::new("Max", "max@example.org"),
            to: vec![Mailbox::new("", "kim@example.org")],
            subject: "Plan".to_owned(),
            received: 1,
            ..Envelope::default()
        },
        flags: Flags::default(),
        preview: String::new(),
    };
    let key = store.save_messages(folder.id, &[new]).unwrap()[0].unwrap();
    let body = Body {
        text: Some("Hallo".to_owned()),
        headers: Some(ReplyHeaders::default()),
        ..Body::default()
    };
    let file = Attachment {
        name: name.to_owned(),
        media_type: "application/pdf".to_owned(),
        size: 7,
        part: 2,
    };
    store.save_body(key, &body, &[file], "Hallo").unwrap();
    key
}

fn reading<'a>(world: &World, cx: &'a mut TestAppContext, name: &str) -> (App<'a>, MessageKey) {
    let mut app = world.start(cx);
    add(&mut app);
    let key = arrives(world, FolderRole::Inbox, name);
    world.servers.tell(1, SyncState::UpToDate { mails: 1 });
    app.settle();
    app.click("nav-inbox");
    app.click(("mail", u64::try_from(key.0).unwrap()));
    (app, key)
}

#[gpui_kit::test]
fn files_are_copied_at_once_and_can_be_taken_off(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);
    let file = world.file("Plan.pdf", b"%PDF");

    attach(&mut app, vec![file.clone()]);
    fs::remove_file(file).unwrap();

    assert_eq!(names(&world), ["Plan.pdf"]);
    assert!(app.shows(("draft-file", 0_u64)));
    let saved = drafts(&world).remove(0).draft.files.remove(0);
    assert_eq!(world.mail_store().file_content(&saved).unwrap(), b"%PDF");

    app.click(("remove-file", 0_u64));
    assert_eq!(names(&world), [] as [&str; 0]);
    assert!(!app.shows(("draft-file", 0_u64)));
}

#[gpui_kit::test]
fn a_file_that_cannot_be_read_is_named(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);
    let gone = world.originals().join("gone.pdf");

    attach(&mut app, vec![gone]);

    assert!(app.shows("file-note"));
    assert_eq!(world.draft_files(), 0);
}

#[gpui_kit::test]
fn a_mail_larger_than_the_server_takes_is_said_so(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = world.start(cx);
    add(&mut app);
    world
        .mail_store()
        .set_size_limit(AccountId(1), Some(100))
        .unwrap();
    app.press("ctrl-n");

    attach(&mut app, vec![world.file("small.txt", &[b'a'; 50])]);
    assert!(!app.shows("file-note"));

    attach(&mut app, vec![world.file("large.txt", &[b'a'; 80])]);
    assert!(app.shows("file-note"));
}

#[gpui_kit::test]
fn a_picture_is_pasted_and_text_still_is_text(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);
    app.click("compose-subject");

    app.cx
        .write_to_clipboard(ClipboardItem::new_string("Pasted".to_owned()));
    app.press("ctrl-v");
    let image = Image::from_bytes(ImageFormat::Png, vec![1, 2, 3]);
    app.cx.write_to_clipboard(ClipboardItem::new_image(&image));
    app.press("ctrl-v");

    let draft = drafts(&world).remove(0).draft;
    assert_eq!(draft.files.len(), 1);
    assert_eq!(draft.files[0].name, "Bild.png");
    assert_eq!(draft.files[0].media_type, "image/png");
    assert_eq!(draft.subject, "Pasted");
}

#[gpui_kit::test]
fn files_dropped_onto_the_composer_are_attached(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = writing(&world, cx);
    let file = world.file("dropped.txt", b"x");
    let position = app
        .cx
        .update(|window, _| window.find("composer").bounds().center());

    // The test window knows what is under the pointer only once the pointer has moved there,
    // and only hears of a drop with a frame drawn before each step, as GPUI's own tests do.
    app.cx
        .simulate_mouse_move(position, None, gpui_kit::Modifiers::none());
    app.cx.update(|window, cx| {
        let paths = gpui_kit::ExternalPaths([file].into_iter().collect());
        let events = [
            FileDropEvent::Entered { position, paths },
            FileDropEvent::Pending { position },
            FileDropEvent::Submit { position },
        ];
        for event in events {
            window.draw(cx).clear(cx);
            window.dispatch_event(event.to_platform_input(), cx);
        }
    });
    app.settle();

    assert_eq!(names(&world), ["dropped.txt"]);
}

#[gpui_kit::test]
fn forwarding_takes_the_files_along(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, key) = reading(&world, cx, "Rechnung.pdf");

    app.press("ctrl-shift-f");

    assert_eq!(*world.servers.files_asked.lock().unwrap(), [(key.0, 2)]);
    assert!(app.shows(("draft-file", 0_u64)));
    app.type_into("compose-subject", "!");
    app.press("ctrl-w");
    assert_eq!(names(&world), ["Rechnung.pdf"]);
}

#[gpui_kit::test]
fn without_its_files_no_forward_is_opened(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _) = reading(&world, cx, "Rechnung.pdf");
    *world.servers.file_fails.lock().unwrap() = Some(SyncError::Gone);

    app.press("ctrl-shift-f");

    assert!(!app.shows("composer"));
    assert!(app.shows("draft-note"));
}

#[gpui_kit::test]
fn a_mail_is_forwarded_as_a_file(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, key) = reading(&world, cx, "Rechnung.pdf");
    *world.servers.mail.lock().unwrap() = b"Subject: Plan\r\n\r\nHallo".to_vec();

    app.click("menu-file");
    for _ in 0..5 {
        app.press("down");
    }
    app.press("enter");

    assert_eq!(*world.servers.whole_asked.lock().unwrap(), [key.0]);
    app.type_into("compose-subject", "!");
    app.press("ctrl-w");
    let draft = drafts(&world).remove(0).draft;
    assert_eq!(draft.files[0].name, "Plan.eml");
    assert_eq!(draft.files[0].media_type, "message/rfc822");
}

#[gpui_kit::test]
fn a_harmless_file_is_opened_from_a_marked_copy(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _) = reading(&world, cx, "Rechnung.pdf");

    app.click(("attachment", 2_u64));

    let path = app.cx.opened_path().unwrap();
    assert!(path.starts_with(world.opened()) && path.ends_with("Rechnung.pdf"));
    assert_eq!(fs::read(&path).unwrap(), b"content");
    let mark = format!("{}:Zone.Identifier", path.display());
    assert!(fs::read_to_string(mark).unwrap().contains("ZoneId=3"));

    drop(app);
    let mut again = world.start(cx);
    again.settle();
    assert!(!path.exists());
}

#[gpui_kit::test]
fn a_program_is_never_opened(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _) = reading(&world, cx, "setup.exe");

    app.click(("attachment", 2_u64));

    assert!(app.shows("file-line"));
    assert_eq!(app.cx.opened_path(), None);
    assert_eq!(*world.servers.files_asked.lock().unwrap(), []);
}

const PLAIN: &str = "From: jo@gmx.de\r\nTo: kim@example.org\r\nSubject: Plan\r\n\
    Content-Type: text/plain\r\n\r\nVom Handy";
const STYLED: &str = "From: jo@gmx.de\r\nSubject: Plan\r\n\
    Content-Type: text/html\r\n\r\n<p style=\"color:red\">Rot</p>";

fn elsewhere<'a>(world: &World, cx: &'a mut TestAppContext, raw: &str) -> (App<'a>, u64) {
    let mut app = world.start(cx);
    add(&mut app);
    let key = arrives(world, FolderRole::Drafts, "a.pdf");
    *world.servers.mail.lock().unwrap() = raw.as_bytes().to_vec();
    world.servers.tell(1, SyncState::UpToDate { mails: 0 });
    app.settle();
    app.click("nav-drafts");
    (app, u64::try_from(key.0).unwrap())
}

#[gpui_kit::test]
fn a_draft_of_another_device_is_written_on(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, row) = elsewhere(&world, cx, PLAIN);

    app.click(("server-draft", row));
    app.click("draft-continue");

    assert!(app.shows("composer"));
    let saved = drafts(&world).remove(0);
    assert_eq!(saved.draft.text, "Vom Handy");
    assert_eq!(saved.draft.to[0].address(), "kim@example.org");
    let copy = world.mail_store().server_draft(saved.id).unwrap();
    assert_eq!(copy.unwrap().uid, 4);
    assert_eq!(world.mail_store().server_drafts().unwrap(), []);
    app.press("ctrl-w");
    assert_eq!(*world.servers.uploads.lock().unwrap(), [] as [i64; 0]);
}

#[gpui_kit::test]
fn looks_that_would_be_lost_are_asked_about_first(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, row) = elsewhere(&world, cx, STYLED);

    app.click(("server-draft", row));
    app.click("draft-continue");
    app.click("as-text-no");
    assert!(!app.shows("composer"));
    assert_eq!(drafts(&world), []);

    app.click("draft-continue");
    app.click("as-text-yes");
    assert!(app.shows("composer"));
    assert_eq!(drafts(&world)[0].draft.text.trim(), "Rot");
}
