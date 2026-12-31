//! The section about the app: its version, who made it, what it is built from and what changed.
//! The changes are those of `CHANGELOG.md`, in English like the notes of a release.

use clove_core::release::{PROJECT_PAGE, release_notes as read_notes};
use gpui_kit::{
    AnyElement, Context, ElementId, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, base::TestSupportExt as _, div, px,
};

use super::SettingsPage;
use crate::{
    components::{ActionButton, ButtonKind, SettingRow, release_notes, said},
    strings,
    updates::VERSION,
};

const CHANGELOG: &str = include_str!("../../../../../CHANGELOG.md");

/// Each version of the changelog with what it says.
fn versions() -> impl Iterator<Item = (&'static str, &'static str)> {
    let sections = CHANGELOG.split("\n## ").skip(1);
    sections.map(|section| section.split_once('\n').unwrap_or((section, "")))
}

/// A row with a button that opens a page in the browser.
fn link_row(
    id: &'static str,
    button: &'static str,
    label: strings::Text,
    button_text: strings::Text,
    note: strings::Text,
    address: String,
) -> AnyElement {
    let open = ActionButton::new(button, button_text, ButtonKind::Secondary)
        .small()
        .on_click(move |_, _, cx| cx.open_url(&address));
    SettingRow::new(id, label)
        .note(note)
        .control(open)
        .into_any_element()
}

impl SettingsPage {
    pub(super) fn about_rows(_: &mut Context<Self>) -> Vec<AnyElement> {
        let version = SettingRow::new("row-about-version", strings::installed_version(VERSION));
        let made = link_row(
            "row-about-made",
            "about-github",
            strings::MADE_BY,
            strings::PROJECT,
            strings::MADE_BY_NOTE,
            PROJECT_PAGE.to_owned(),
        );
        let licenses = link_row(
            "row-about-licenses",
            "about-licenses",
            strings::LICENSES,
            strings::SHOW_LICENSES,
            strings::LICENSES_NOTE,
            format!("{PROJECT_PAGE}/blob/main/THIRD-PARTY-LICENSES.txt"),
        );
        vec![version.into_any_element(), made, licenses]
    }

    pub(super) fn change_rows(cx: &mut Context<Self>) -> Vec<AnyElement> {
        let heading = said(strings::CHANGES.get())
            .pt(px(20.))
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD);
        let sections = versions().enumerate().map(|(index, (version, text))| {
            // The id keeps the lines of one version apart from those of another.
            div()
                .id(ElementId::from(("about-changes", index)))
                .flex()
                .flex_col()
                .gap(px(6.))
                .pt(px(14.))
                .child(said(version.trim()).font_weight(FontWeight::MEDIUM))
                .child(release_notes(&read_notes(text), cx))
                .test_support()
                .into_any_element()
        });
        std::iter::once(heading.into_any_element())
            .chain(sections)
            .collect()
    }
}
