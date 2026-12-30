//! How the composer looks: the lines of the mail, its text and the format bar.

use std::{collections::HashMap, rc::Rc};

use clove_core::compose::{all_usable, typed_recipients};
use gpui_kit::{
    AnyElement, Context, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Window, base::TestSupportExt as _, div,
    px,
};
use jiff::{Timestamp, tz::TimeZone};

use super::Composer;
use crate::{
    components::{
        FieldState, Link, MailView, Scrolled, SenderChip, TextArea, TextField, address_mark,
        form_block, form_row, format_bar, said,
    },
    strings, theme,
};

impl Composer {
    fn senders(&self, cx: &mut Context<Self>) -> AnyElement {
        let chips: Vec<_> = self
            .accounts
            .iter()
            .map(|account| {
                let (id, settings) = (account.id, &account.settings);
                let mark = address_mark(settings.symbol, settings.color, cx);
                let pick = cx.listener(move |this: &mut Self, _, _, cx| this.pick_sender(id, cx));
                let number = u64::try_from(id.0).unwrap_or_default();
                let address = settings.address.as_str().to_owned();
                SenderChip::new(("from", number), mark, address, pick).chosen(id == self.account)
            })
            .collect();
        form_block(
            strings::FROM.get(),
            div().flex().flex_wrap().gap(px(6.)).children(chips),
        )
    }

    /// A line for recipients, marked once the keyboard left it with something unusable.
    fn recipient_line(
        id: &'static str,
        label: &'static str,
        field: &Entity<FieldState>,
        window: &Window,
        cx: &Context<Self>,
    ) -> TextField {
        let state = field.read(cx);
        let typing = state.focus_handle(cx).is_focused(window);
        let wrong = !typing && !all_usable(&typed_recipients(&state.value()));
        TextField::new(id, label, field).bare().wrong(wrong)
    }

    fn head(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let to = Self::recipient_line("compose-to", strings::TO.get(), &self.to, window, cx);
        let more = (!self.copies_shown).then(|| {
            let show = cx.listener(|this: &mut Self, _, window, cx| this.show_copies(window, cx));
            Link::new("show-copies", strings::SHOW_COPIES.get(), show)
        });
        let to = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(div().flex_1().min_w_0().child(to))
            .children(more);
        let copies = self.copies_shown.then(|| {
            let cc = Self::recipient_line("compose-cc", strings::CC, &self.cc, window, cx);
            let bcc = Self::recipient_line("compose-bcc", strings::BCC, &self.bcc, window, cx);
            [form_row(strings::CC, cc), form_row(strings::BCC, bcc)]
        });
        let subject = strings::SUBJECT.get();
        let subject = TextField::new("compose-subject", subject, &self.subject).bare();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .child(self.senders(cx))
            .child(form_row(strings::TO.get(), to))
            .children(copies.into_iter().flatten())
            .child(form_row(strings::SUBJECT.get(), subject))
            .into_any_element()
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = theme::current(cx);
        let (line, radius, muted) = (theme.colors.line, theme.radii.control, theme.colors.muted);
        let content = match &self.preview {
            None => {
                TextArea::new("compose-text", strings::TEXT_HINT, &self.text).into_any_element()
            }
            Some(read) if read.blocks.is_empty() => said(strings::PREVIEW_EMPTY.get())
                .p(px(12.))
                .text_color(muted)
                .into_any_element(),
            Some(read) => {
                let view = MailView::new(Rc::clone(read), Rc::new(HashMap::new())).plain();
                let view = div()
                    .id("compose-preview")
                    .test_support()
                    .p(px(12.))
                    .child(view);
                Scrolled::column("preview-scroll", div().child(view))
                    .size_full()
                    .into_any_element()
            }
        };
        div()
            .flex_1()
            .min_h_0()
            .rounded(px(radius))
            .border_1()
            .border_color(line)
            .child(content)
            .into_any_element()
    }

    /// The quiet line that says how saving went.
    fn state_line(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = &theme::current(cx).colors;
        let (words, color): (SharedString, _) = if self.saving.failed {
            (strings::DRAFT_NOT_SAVED.into(), c.bad)
        } else if self.saving.only_here {
            (strings::DRAFT_ONLY_HERE.into(), c.muted)
        } else {
            let at = Timestamp::from_second(self.saving.at?).ok()?;
            let at = at.to_zoned_datetime(TimeZone::system());
            let words = format!("{} {:02}:{:02}", strings::SAVED_AT, at.hour(), at.minute());
            (words.into(), c.muted)
        };
        let line = said(words).text_size(px(12.)).text_color(color);
        Some(
            div()
                .id("draft-state")
                .test_support()
                .child(line)
                .into_any_element(),
        )
    }

    fn foot(&self, cx: &mut Context<Self>) -> AnyElement {
        let composer = cx.entity().downgrade();
        let preview = composer.clone();
        let bar = format_bar(
            self.preview.is_some(),
            move |button, window, cx| {
                // The window is closing if the composer is gone.
                let _ = composer.update(cx, |this, cx| this.apply(button, window, cx));
            },
            move |window, cx| {
                let _ = preview.update(cx, |this, cx| this.toggle_preview(window, cx));
            },
        );
        let quote = self.quotes(cx).then(|| {
            let remove =
                cx.listener(|this: &mut Self, _, window, cx| this.remove_quote(window, cx));
            Link::new("remove-quote", strings::REMOVE_QUOTE.get(), remove)
        });
        let left = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(bar)
            .children(quote);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(left)
            .children(self.state_line(cx))
            .into_any_element()
    }
}

impl Render for Composer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let head = self.head(window, cx);
        let body = self.body(cx);
        let foot = self.foot(cx);
        let theme = theme::current(cx);
        div()
            .id("composer")
            .test_support()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(16.))
            .rounded(px(theme.radii.panel))
            .bg(theme.colors.panel)
            .child(head)
            .child(body)
            .child(foot)
    }
}
