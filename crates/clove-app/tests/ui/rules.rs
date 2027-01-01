//! The rules page: making a rule from a mail, the preview, applying, ordering and copying.

use clove_core::{
    mail::{AccountId, FolderId, FolderRole, MessageKey},
    rules::{Compare, Condition, Deed, Matching, Part, RuleDefinition},
};
use clove_store::{ListedFolder, MailStore};
use clove_sync::SyncState;
use gpui_kit::{KeyUpEvent, Keystroke, TestAppContext};

use crate::{
    arranging::choose,
    common::{App, World},
    folders::ADDRESS,
    reader::{arrives, open_inbox, pick, started},
};

fn listed(name: &str, role: Option<FolderRole>) -> ListedFolder {
    ListedFolder {
        name: name.to_owned(),
        role,
        delimiter: Some("/".to_owned()),
        selectable: true,
    }
}

/// The app with two mails of one sender in its inbox and the folder "Rechnungen".
fn setup<'a>(world: &World, cx: &'a mut TestAppContext) -> (App<'a>, [MessageKey; 2], FolderId) {
    let mut app = started(world, cx);
    let keys = [1, 2].map(|uid| arrives(world, uid, Some("<p>Hallo</p>")));
    let mut store = world.mail_store();
    let there = [
        listed("INBOX", Some(FolderRole::Inbox)),
        listed("Rechnungen", None),
    ];
    store.set_folders(AccountId(1), &there).unwrap();
    let folders = store.folders(AccountId(1)).unwrap();
    let bills = folders.iter().find(|f| f.name == "Rechnungen").unwrap().id;
    world.servers.tell(1, SyncState::FoldersChanged);
    app.settle();
    open_inbox(&mut app, world);
    (app, keys, bills)
}

fn rule(word: &str, deed: Deed) -> RuleDefinition {
    RuleDefinition {
        matching: Matching::All,
        conditions: vec![Condition::Words {
            part: Part::Subject,
            compare: Compare::Contains,
            value: word.to_owned(),
        }],
        deeds: vec![deed],
        folder: Some("Rechnungen".to_owned()),
    }
}

fn in_folder(store: &MailStore, folder: FolderId) -> usize {
    store.folder_mails(folder).unwrap().len()
}

fn number(id: i64) -> u64 {
    u64::try_from(id).unwrap()
}

/// Chooses the first folder of the dialog for the deed in its second line.
fn choose_folder(app: &mut App<'_>) {
    app.click(("deed-folder", 2_u64));
    app.press("down");
    app.press("enter");
}

#[gpui_kit::test]
fn a_rule_from_a_mail_shows_what_fits_and_applies_to_it(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, newest], bills) = setup(&world, cx);
    pick(&mut app, newest);

    app.click("rule-from-mail");
    assert!(!app.shows("preview-count"), "no folder yet");
    choose_folder(&mut app);

    assert!(app.shows(("sample", 0_usize)) && app.shows(("sample", 1_usize)));
    app.click("rule-apply");

    let store = world.mail_store();
    assert_eq!(in_folder(&store, bills), 2);
    let rules = store.rules(AccountId(1)).unwrap();
    assert_eq!(rules[0].definition.deeds, [Deed::MoveTo(bills)]);
    assert_eq!(
        rules[0].definition.conditions,
        [Condition::Words {
            part: Part::Sender,
            compare: Compare::Is,
            value: "post@example.org".to_owned(),
        }]
    );
    assert!(!app.shows("rule-save") && !app.shows("rules-page"));
    assert_eq!(*world.servers.pushed.lock().unwrap().last().unwrap(), 1);
    app.press("ctrl-shift-e");
    assert!(app.shows(("logged", 0_usize)) && app.shows(("logged", 1_usize)));
}

/// Presses and releases Enter: a button acts when the key is let go.
fn activate(app: &mut App<'_>) {
    app.press("enter");
    let keystroke = Keystroke::parse("enter").unwrap();
    app.cx.simulate_event(KeyUpEvent { keystroke });
    app.settle();
}

#[gpui_kit::test]
fn a_new_rule_is_made_with_the_keyboard_alone(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, _) = setup(&world, cx);

    app.press("ctrl-shift-e");
    assert!(app.shows("rules-page") && app.shows("no-rules"));
    // The button for a new rule is one of the stops of Tab.
    for stops in 1..40 {
        app.press("ctrl-shift-e");
        for _ in 0..stops {
            app.press("tab");
        }
        activate(&mut app);
        if app.shows("rule-save") {
            break;
        }
        app.press("escape");
    }
    assert!(app.shows("rule-save"), "no way to a new rule by keys");
    app.press("escape");
    assert!(!app.shows("rule-save"));
}

#[gpui_kit::test]
fn a_rule_that_misses_something_says_what_and_saves_nothing(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, _) = setup(&world, cx);
    app.press("ctrl-shift-e");
    app.click("new-rule");

    app.click("rule-save");

    assert!(app.shows("rule-trouble"));
    assert_eq!(world.mail_store().rules(AccountId(1)).unwrap().len(), 0);
}

#[gpui_kit::test]
fn rules_are_switched_ordered_and_deleted(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, bills) = setup(&world, cx);
    let mut store = world.mail_store();
    let first = store
        .add_rule(AccountId(1), &rule("a", Deed::MoveTo(bills)))
        .unwrap();
    let second = store
        .add_rule(AccountId(1), &rule("b", Deed::MarkRead))
        .unwrap();
    app.press("ctrl-shift-e");

    app.click(("rule-switch", number(first.0)));
    app.click(("rule-up", number(second.0)));

    let rules = store.rules(AccountId(1)).unwrap();
    assert_eq!([rules[0].id, rules[1].id], [second, first]);
    assert!(!rules[1].enabled);

    app.click(("rule-edit", number(second.0)));
    app.click("rule-delete");
    assert_eq!(
        store.rules(AccountId(1)).unwrap().len(),
        2,
        "one click only asks"
    );
    app.click("rule-delete");

    assert_eq!(store.rules(AccountId(1)).unwrap().len(), 1);
    assert!(!app.shows(("rule", number(second.0))));
}

#[gpui_kit::test]
fn the_dialog_of_an_address_has_its_rules_on_a_tab(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, bills) = setup(&world, cx);
    let mut store = world.mail_store();
    let id = store
        .add_rule(AccountId(1), &rule("a", Deed::MoveTo(bills)))
        .unwrap();
    // "Edit" is the first entry of the menu of an address.
    choose(&mut app, ADDRESS, 1);
    app.click(("account-tabs", 2_usize));

    assert!(app.shows("rules-page") && app.shows(("rule", number(id.0))));
    app.click(("rule-switch", number(id.0)));
    app.click("new-rule");
    assert!(app.shows("rule-save"));
    app.press("escape");
    assert!(!app.shows("rule-save") && app.shows("rules-page"));

    app.click(("rule-edit", number(id.0)));
    app.click("rule-delete");
    app.click("rule-delete");
    assert!(!app.shows(("rule", number(id.0))), "the tab reads anew");
    assert!(app.shows("no-rules"));
    app.click("account-cancel");
    assert!(!app.shows("rules-page"));
    assert_eq!(store.rules(AccountId(1)).unwrap().len(), 0);
}

#[gpui_kit::test]
fn a_rule_whose_folder_went_says_so(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, _, bills) = setup(&world, cx);
    let mut store = world.mail_store();
    let id = store
        .add_rule(AccountId(1), &rule("a", Deed::MoveTo(bills)))
        .unwrap();
    let only = [listed("INBOX", Some(FolderRole::Inbox))];
    store.set_folders(AccountId(1), &only).unwrap();

    app.press("ctrl-shift-e");

    let said = app.label("warning");
    assert!(said.contains("Rechnungen"), "{said}");
    assert!(app.shows(("rule", number(id.0))));
}

#[gpui_kit::test]
fn the_preview_says_that_a_rule_above_takes_the_mails(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, newest], bills) = setup(&world, cx);
    world
        .mail_store()
        .add_rule(AccountId(1), &rule("Abrechnung", Deed::MoveTo(bills)))
        .unwrap();
    pick(&mut app, newest);

    app.click("rule-from-mail");
    choose_folder(&mut app);

    assert!(app.shows("preview-taken"));
    assert!(!app.shows("rule-apply"), "nothing is left for it to do");
}

#[gpui_kit::test]
fn a_rule_can_say_that_mails_are_important(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, newest], _) = setup(&world, cx);
    pick(&mut app, newest);
    app.click("rule-from-mail");

    app.click(("deed-kind", 2_u64));
    for _ in 0..5 {
        app.press("down");
    }
    app.press("enter");
    app.click("rule-apply");

    let store = world.mail_store();
    let rules = store.rules(AccountId(1)).unwrap();
    assert_eq!(rules[0].definition.deeds, [Deed::Important]);
}

#[gpui_kit::test]
fn a_rule_with_a_deadline_is_written_applied_and_logged(cx: &mut TestAppContext) {
    let world = World::new();
    let (mut app, [_, newest], _) = setup(&world, cx);
    let store = world.mail_store();
    let there = [
        listed("INBOX", Some(FolderRole::Inbox)),
        listed("Papierkorb", Some(FolderRole::Trash)),
    ];
    world
        .mail_store()
        .set_folders(AccountId(1), &there)
        .unwrap();
    world.servers.tell(1, SyncState::FoldersChanged);
    app.settle();
    pick(&mut app, newest);
    app.click("rule-from-mail");

    app.click(("deed-kind", 2_u64));
    for _ in 0..4 {
        app.press("down");
    }
    app.press("enter");

    assert!(app.shows(("deed-days", 2_u64)) && app.shows(("deed-note", 2_u64)));
    assert!(app.shows("preview-deletes"));
    app.click("rule-apply");
    let rules = store.rules(AccountId(1)).unwrap();
    assert_eq!(rules[0].definition.deeds, [Deed::TrashFor(30)]);
    let trash = store.trash(AccountId(1)).unwrap().unwrap();
    assert_eq!(in_folder(&store, trash), 2);
    app.press("ctrl-shift-e");
    assert!(app.shows(("logged", 0_usize)) && app.shows(("logged", 1_usize)));
}
