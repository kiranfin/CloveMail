//! Buttons of every kind.

use clove_app::{
    components::{
        ActionButton, ButtonKind, IconButton, Link, TextButton, ToolButton, search_button,
        tool_separator,
    },
    theme,
};
use gpui_kit::{AnyElement, App, IntoElement as _};

use crate::{block, columns, row, t};

pub fn page(cx: &App) -> AnyElement {
    columns(
        vec![
            block(t("Knöpfe", "Buttons"), action_buttons(), cx),
            block(t("Werkzeuge", "Tools"), tools(cx), cx),
        ],
        vec![
            block(t("Nur Symbole", "Icons only"), icon_buttons(), cx),
            block(t("Wörter", "Words"), words(cx), cx),
        ],
    )
}

fn action_buttons() -> Vec<AnyElement> {
    let kinds = [
        (ButtonKind::Primary, t("Senden", "Send")),
        (ButtonKind::Secondary, t("Abbrechen", "Cancel")),
        (ButtonKind::SecondaryDanger, t("Löschen …", "Delete …")),
        (
            ButtonKind::Danger,
            t("Endgültig löschen", "Delete for good"),
        ),
    ];
    let line = |suffix: &'static str, shape: fn(ActionButton) -> ActionButton| {
        let buttons = kinds.iter().enumerate().map(|(index, &(kind, label))| {
            let id = gpui_kit::ElementId::from((suffix, index));
            shape(ActionButton::new(id, label, kind)).into_any_element()
        });
        row(buttons.collect())
    };
    vec![
        line("plain", |button| button),
        line("small", ActionButton::small),
        line("off", |button| button.enabled(false)),
        row(vec![
            ActionButton::new("with-icon", t("Antworten", "Reply"), ButtonKind::Secondary)
                .icon("reply")
                .tooltip(t("Dem Absender antworten", "Reply to the sender"))
                .into_any_element(),
        ]),
    ]
}

fn tools(cx: &App) -> Vec<AnyElement> {
    let tool = |id: &'static str, icon, label: &'static str| {
        ToolButton::new(id, icon, label, |_, _, _| {})
    };
    vec![
        row(vec![
            tool("compose", "compose", t("Neue Mail", "New mail"))
                .primary()
                .into_any_element(),
            tool_separator(cx).into_any_element(),
            tool("reply-tool", "reply", t("Antworten", "Reply"))
                .keys(Some("R".into()))
                .into_any_element(),
            tool("archive", "archive", t("Archivieren", "Archive"))
                .count(3)
                .into_any_element(),
            tool("trash", "trash", t("Löschen", "Delete"))
                .icon_only(true)
                .into_any_element(),
        ]),
        row(vec![
            tool("on", "look", t("Gestalten", "Design"))
                .switched_on(true)
                .into_any_element(),
            tool("grey", "move", t("Verschieben", "Move"))
                .enabled(false)
                .why(Some(t("Keine Mail gewählt", "No mail selected").into()))
                .into_any_element(),
            search_button(
                "search",
                t("Suchen", "Search"),
                Some(t("Strg+K", "Ctrl+K").into()),
                |_, _, _| {},
            ),
        ]),
    ]
}

fn icon_buttons() -> Vec<AnyElement> {
    let button = |id: &'static str, icon, label: &'static str| {
        IconButton::new(id, icon, label, |_, _, _| {})
    };
    vec![row(vec![
        button("add", "plus", t("Hinzufügen", "Add")).into_any_element(),
        button("pressed", "panel", t("Seitenleiste", "Side panel"))
            .pressed(true)
            .into_any_element(),
        button("disabled", "close", t("Schließen", "Close"))
            .enabled(false)
            .into_any_element(),
    ])]
}

fn words(cx: &App) -> Vec<AnyElement> {
    let c = &theme::current(cx).colors;
    let word = |id: &'static str, text: &'static str| {
        TextButton::new(id, text, t("Anzeigen", "Show"), |_, _, _| {})
    };
    vec![
        row(vec![
            word("plain-word", t("3 ungelesen", "3 unread")).into_any_element(),
            word("pressed-word", t("Nur wichtige", "Important only"))
                .pressed(true)
                .into_any_element(),
            word("toned", t("Nicht gesendet", "Not sent"))
                .toned(c.bad)
                .icon("warn")
                .into_any_element(),
            word("followed", t("Posteingang", "Inbox"))
                .followed_by(" 4", c.accent)
                .into_any_element(),
        ]),
        row(vec![
            Link::new(
                "link",
                t("Im Browser öffnen", "Open in browser"),
                |_, _, _| {},
            )
            .into_any_element(),
        ]),
    ]
}
