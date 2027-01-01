//! Settings and rules lie above the page: what closes them, what opens above them and where
//! the keyboard goes.

use gpui_kit::TestAppContext;

use crate::{
    common::{App, World},
    reader::{arrives, open_inbox, pick, started},
};

/// The settings, with the dialog of the only address on its rules above them.
fn rules_over_settings(app: &mut App<'_>) {
    app.press("ctrl-,");
    app.click("section-rules");
    app.click(("settings-rules", 1_u64));
}

#[gpui_kit::test]
fn settings_close_with_escape_and_open_where_they_were_left(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    app.press("ctrl-,");
    app.click("section-writing");

    app.press("escape");
    assert!(!app.shows("settings-page"));
    app.press("ctrl-,");

    assert!(app.shows(("settings-undo", 0_usize)));
    app.click("modal-close");
    assert!(!app.shows("settings-page"));
}

#[gpui_kit::test]
fn escape_closes_one_dialog_at_a_time(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    rules_over_settings(&mut app);
    app.click("new-rule");

    app.press("escape");
    assert!(!app.shows("rule-save") && app.shows("rules-page"));
    app.press("escape");
    assert!(!app.shows("rules-page") && app.shows("settings-page"));
    app.press("escape");
    assert!(!app.shows("settings-page"));
}

#[gpui_kit::test]
fn a_dialog_gives_the_keyboard_back_to_the_settings(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    app.press("ctrl-,");
    app.click(("settings-edit", 1_u64));

    app.click("dialog-close");
    app.press("escape");

    assert!(!app.shows("settings-page"));
}

#[gpui_kit::test]
fn escape_closes_an_open_menu_before_the_settings(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    app.press("ctrl-,");
    app.click("section-notify");
    app.click("notify-quiet");
    app.click("notify-from");

    app.press("escape");
    assert!(app.shows("settings-page"));
    app.press("escape");

    assert!(!app.shows("settings-page"));
}

#[gpui_kit::test]
fn escape_closes_an_open_list_before_the_editor(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    app.press("ctrl-shift-e");
    app.click("new-rule");
    app.click(("deed-kind", 2_u64));

    app.press("escape");
    assert!(app.shows("rule-save"));
    app.press("escape");

    assert!(!app.shows("rule-save") && app.shows("rules-page"));
}

#[gpui_kit::test]
fn keys_do_not_lead_past_the_rules_to_another_page(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    rules_over_settings(&mut app);

    app.press("ctrl-k");

    assert!(app.shows("rules-page") && app.shows("settings-page"));
}

#[gpui_kit::test]
fn keys_do_not_open_settings_above_the_editor(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    app.press("ctrl-shift-e");
    app.click("new-rule");

    app.press("ctrl-,");

    assert!(app.shows("rule-save") && app.shows("rules-page"));
    assert!(!app.shows("settings-page"));
}

#[gpui_kit::test]
fn a_draft_below_the_settings_is_not_closed_by_keys(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    app.press("ctrl-n");
    app.press("ctrl-,");

    app.press("ctrl-w");
    app.press("escape");

    assert!(app.shows("composer"));
}

#[gpui_kit::test]
fn a_rule_from_a_mail_is_written_above_the_inbox(cx: &mut TestAppContext) {
    let world = World::new();
    let mut app = started(&world, cx);
    let key = arrives(&world, 1, Some("<p>Hallo</p>"));
    open_inbox(&mut app, &world);
    pick(&mut app, key);

    app.click("rule-from-mail");
    assert!(app.shows("rule-save") && !app.shows("rules-page"));
    app.press("escape");

    assert!(!app.shows("rule-save") && app.shows("rule-from-mail"));
}
