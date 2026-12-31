//! The list of the drafts, and moving through it.

use std::ops::Range;

use clove_core::{
    compose::to_html,
    mail::{Mailbox, preview},
    mail_html::readable,
};
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement as _, KeyDownEvent,
    ParentElement as _, ScrollStrategy, SharedString, Styled as _, Window,
    base::TestSupportExt as _, div, prelude::FluentBuilder as _, px, uniform_list,
};
use jiff::ZonedDateTime;

use super::{Drafts, Entry};
use crate::{
    components::{
        Cascade, DRAFT_ROW, DraftRow, PanelHeading, Scrolled, address_mark, notice, panel, said,
    },
    shortcuts::{self, Does, Place},
    strings, theme,
    views::inbox::{date_label, row_after},
};

/// Width of the list, as that of the inbox.
pub(super) const WIDTH: f32 = 360.;

/// The first words of a draft written here, without the marks of its formatting.
fn first_words(text: &str) -> String {
    // The quote goes first: once formatted, nothing marks it as one any more.
    let own = text
        .lines()
        .filter(|line| !line.trim_start().starts_with('>'));
    let own = own.collect::<Vec<_>>().join("\n");
    match to_html(&own) {
        Some(html) => preview(&readable(None, Some(&html))),
        None => preview(&own),
    }
}

/// What a row says: its strongest line and the quieter ones below. A draft without recipient
/// and subject shows its first words rather than two placeholders.
fn lines(to: &[Mailbox], subject: &str, words: String) -> (SharedString, [SharedString; 2]) {
    let names: Vec<_> = to.iter().map(Mailbox::shown_as).collect();
    let subject = subject.trim();
    if names.is_empty() && subject.is_empty() && !words.is_empty() {
        return (
            words.into(),
            [SharedString::default(), SharedString::default()],
        );
    }
    let title = if names.is_empty() {
        strings::NO_RECIPIENT.into()
    } else {
        names.join(", ").into()
    };
    let subject = if subject.is_empty() {
        strings::NO_SUBJECT.into()
    } else {
        subject.to_owned().into()
    };
    (title, [subject, words.into()])
}

impl Drafts {
    fn row(&self, entry: Entry, cursor: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let account = self.accounts.iter().find(|a| a.id == entry.account())?;
        let settings = &account.settings;
        let (id, key, (title, below)) = match entry {
            Entry::Here(saved) => {
                let draft = &saved.draft;
                let words = first_words(&draft.text);
                ("draft", saved.id.0, lines(&draft.to, &draft.subject, words))
            }
            Entry::There(listed) => {
                let words = listed.preview.clone();
                let lines = lines(&listed.to, &listed.subject, words);
                ("server-draft", listed.key.0, lines)
            }
        };
        let pick = entry.pick();
        let click = cx.listener(move |this: &mut Self, event: &ClickEvent, window, cx| {
            this.focus.focus(window, cx);
            this.select(pick, cx);
            if event.click_count() == 2 {
                this.open_picked(cx);
            }
        });
        let number = u64::try_from(key).unwrap_or_default();
        let mark = address_mark(settings.symbol, settings.color, cx);
        let date = date_label(entry.changed(), &ZonedDateTime::now());
        let row = DraftRow::new((id, number), mark, title, date, click)
            .below(below)
            .selected(self.picked == Some(pick), cursor);
        Some(div().h(px(DRAFT_ROW)).child(row).into_any_element())
    }

    /// The rows that are on screen.
    fn rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let cursor = self.focus.is_focused(window);
        let listed = self.listed();
        let shown = listed.get(range).unwrap_or_default();
        let only = self.only.map_or(0, |only| only.0.unsigned_abs());
        let parts = Cascade::of("draft-rows-in", only, window, cx);
        let rows = shown
            .iter()
            .filter_map(|&entry| self.row(entry, cursor, cx))
            .enumerate();
        rows.map(|(at, row)| parts.part(at, row).into_any_element())
            .collect()
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        // A key that is held must not open or throw away one draft after the other.
        match shortcuts::pressed(Place::Drafts, &event.keystroke) {
            Some(Does::Open) if !event.is_held => self.open_picked(cx),
            Some(Does::DiscardDraft) if !event.is_held => self.discard_picked(cx),
            Some(Does::Step) => {
                let picks = self.picks();
                let at = picks.iter().position(|&pick| Some(pick) == self.picked);
                let Some(row) = row_after(&event.keystroke.key, at, picks.len()) else {
                    return;
                };
                if let Some(&pick) = picks.get(row) {
                    self.select(pick, cx);
                    self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    /// The body of the panel as what takes the keyboard, also while nothing is listed. A
    /// ring shows that it does where no row can.
    fn keyboard(
        &self,
        body: AnyElement,
        empty: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ring = if self.focus.is_focused(window) {
            theme::current(cx).colors.accent.into()
        } else {
            gpui_kit::transparent_black()
        };
        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .flex()
            .flex_col()
            .when(empty, |this| this.border_1().border_color(ring))
            .child(body)
            .into_any_element()
    }

    fn rows_or_state(&self, count: usize, cx: &mut Context<Self>) -> AnyElement {
        if self.here.is_none() {
            return notice(strings::DRAFTS_UNREADABLE, true, None, cx);
        }
        if count == 0 {
            return notice(strings::NO_DRAFTS, false, None, cx);
        }
        let list = uniform_list("draft-rows", count, cx.processor(Self::rows));
        let list = Scrolled::rows("drafts-scroll", list, &self.scroll).size_full();
        div()
            .id("drafts-list")
            .test_support()
            .size_full()
            .child(list)
            .into_any_element()
    }

    pub(super) fn list_panel(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let only = self.accounts.iter().find(|a| Some(a.id) == self.only);
        let place: SharedString = only.map_or_else(
            || strings::ALL_ADDRESSES.into(),
            |account| account.settings.name.clone().into(),
        );
        let heading = PanelHeading {
            icon: "compose",
            title: strings::DRAFTS.into(),
            active: true,
            tools: vec![
                said(place)
                    .min_w_0()
                    .truncate()
                    .text_color(muted)
                    .into_any_element(),
            ],
        };
        let count = self.listed().len();
        let foot = match count {
            _ if self.here.is_none() => String::new(),
            1 => strings::ONE_DRAFT.get().to_owned(),
            count => format!("{count} {}", strings::DRAFT_COUNT),
        };
        let body = self.rows_or_state(count, cx);
        let body = self.keyboard(body, count == 0, window, cx);
        panel("drafts-panel", heading, body, foot, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_words_carry_no_marks_of_formatting_and_no_quote() {
        let text = "Für das **Sommerfest** fehlt:\n\n> alt\n\n- Salat";
        assert_eq!(first_words(text), "Für das Sommerfest fehlt: Salat");
    }

    #[test]
    fn a_draft_without_recipient_and_subject_shows_its_first_words() {
        let (title, below) = lines(&[], " ", "Hallo zusammen".to_owned());
        assert_eq!(title, "Hallo zusammen");
        assert!(below.iter().all(|line| line.is_empty()));

        let (_, below) = lines(&[], "Plan", "Hallo".to_owned());
        assert_eq!(below[0], "Plan");
        assert_eq!(below[1], "Hallo");
    }
}
