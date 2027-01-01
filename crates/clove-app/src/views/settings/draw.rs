//! The frame of the settings: the sections at the left, and the picked one with its heading.

use gpui_kit::{
    AnyElement, App, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Styled as _, Window, base::TestSupportExt as _, div, px,
};

use super::{Section, SettingsAsk, SettingsPage};
use crate::{
    components::{Appear, Modal, NavEntry, OpenMenu, Scrolled, icon, said},
    strings::{self, Text},
    theme,
};

/// Width of the list of sections.
const SECTIONS: f32 = 220.;
/// How wide a section gets, so that a control stays near what it belongs to.
const WIDEST: f32 = 640.;

/// A line in small muted letters, such as for a list with nothing in it.
pub(super) fn quiet(id: &'static str, text: Text, cx: &App) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .id(id)
        .test_support()
        .py(px(10.))
        .text_color(muted)
        .child(said(text.get()))
        .into_any_element()
}

impl Section {
    /// Every section, in the order of the list.
    const ALL: [Self; 10] = [
        Self::Addresses,
        Self::Reading,
        Self::Writing,
        Self::Rules,
        Self::Trash,
        Self::Notifications,
        Self::Start,
        Self::Language,
        Self::Updates,
        Self::About,
    ];

    const fn name(self) -> Text {
        match self {
            Self::Addresses => strings::ADDRESSES,
            Self::Reading => strings::SECTION_READING,
            Self::Writing => strings::SECTION_WRITING,
            Self::Rules => strings::SECTION_RULES,
            Self::Trash => strings::SECTION_TRASH,
            Self::Notifications => strings::SECTION_NOTIFY,
            Self::Start => strings::SECTION_START,
            Self::Language => strings::SECTION_LANGUAGE,
            Self::Updates => strings::SECTION_UPDATES,
            Self::About => strings::SECTION_ABOUT,
        }
    }

    const fn note(self) -> Text {
        match self {
            Self::Addresses => strings::ADDRESSES_NOTE,
            Self::Reading => strings::READING_NOTE,
            Self::Writing => strings::WRITING_NOTE,
            Self::Rules => strings::RULES_SECTION_NOTE,
            Self::Trash => strings::TRASH_NOTE,
            Self::Notifications => strings::NOTIFY_NOTE,
            Self::Start => strings::START_NOTE,
            Self::Language => strings::LANGUAGE_NOTE,
            Self::Updates => strings::UPDATES_NOTE,
            Self::About => strings::ABOUT_NOTE,
        }
    }

    const fn id(self) -> (&'static str, &'static str) {
        match self {
            Self::Addresses => ("section-addresses", "mail"),
            Self::Reading => ("section-reading", "book"),
            Self::Writing => ("section-writing", "compose"),
            Self::Rules => ("section-rules", "spam"),
            Self::Trash => ("section-trash", "trash"),
            Self::Notifications => ("section-notify", "bell"),
            Self::Start => ("section-start", "start"),
            Self::Language => ("section-language", "look"),
            Self::Updates => ("section-updates", "download"),
            Self::About => ("section-about", "info"),
        }
    }
}

impl SettingsPage {
    fn sections(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let entries = Section::ALL.map(|section| {
            let (id, glyph) = section.id();
            let show = cx.listener(move |this: &mut Self, _, _, cx| this.show(section, cx));
            NavEntry::new(id, icon(glyph, c.text), section.name(), show)
                .current(section == self.section)
        });
        div()
            .w(px(SECTIONS))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(px(10.))
            .pt(px(12.))
            .border_r_1()
            .border_color(c.line)
            .children(entries)
            .into_any_element()
    }

    /// The heading of the picked section and what is in it.
    fn picked(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let content = match self.section {
            Section::Addresses => self.address_rows(cx),
            Section::Reading => vec![self.glance_row(cx), self.pictures_row(cx)],
            Section::Writing => vec![self.undo_row(cx)],
            Section::Rules => self.rule_rows(cx),
            Section::Trash => vec![self.trash.clone().into_any_element()],
            Section::Notifications => self.notify_rows(cx),
            Section::Start => self.sender_rows(cx),
            Section::Language => self.language_rows(cx),
            Section::Updates => self.update_rows(cx),
            Section::About => {
                let mut rows = Self::about_rows(cx);
                rows.extend(Self::change_rows(cx));
                rows
            }
        };
        let header = div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .pb(px(16.))
            .child(
                said(self.section.name().get())
                    .text_size(px(24.))
                    .line_height(px(30.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(said(self.section.note().get()).text_color(muted));
        let column = div()
            .flex()
            .flex_col()
            .max_w(px(WIDEST))
            .px(px(32.))
            .py(px(24.))
            .child(header)
            .children(content);
        // Each section comes in anew.
        let id = ("section-in", self.section as usize);
        let column = Appear::new(id, div().child(column)).rising(18.);
        Scrolled::column("settings-scroll", div().child(column))
            .flex_1()
            .min_w_0()
            .min_h_0()
            .into_any_element()
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = self.sections(cx);
        let picked = self.picked(cx);
        let page = div()
            .id("settings-page")
            .test_support()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .child(sections)
            .child(picked)
            .children(self.menu.as_ref().map(OpenMenu::element));
        let asks = cx.entity().downgrade();
        let close = move |_: &mut Window, cx: &mut App| {
            // The window is closing if the page is gone.
            let _ = asks.update(cx, |_, cx| cx.emit(SettingsAsk::Close));
        };
        let modal = Modal::new(strings::SETTINGS, &self.focus, close).child(page);
        div().absolute().inset_0().child(modal)
    }
}
