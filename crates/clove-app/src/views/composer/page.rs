//! How the composer looks: the lines of the mail, its text and the format bar.

use std::{collections::HashMap, rc::Rc};

use gpui_kit::{
    AnyElement, Context, ExternalPaths, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Window, base::TestSupportExt as _, base::input::Paste, div,
    px,
};
use jiff::{Timestamp, tz::TimeZone};

use super::{super::Bold, Composer};
use crate::{
    components::{
        CheckRow, Link, MailView, Scrolled, SenderChip, TextArea, TextField, address_mark,
        form_block, form_row, format_bar, said,
    },
    strings, theme,
};

impl Composer {
    /// One chip for every address that can write.
    fn senders(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut chips = Vec::new();
        let mut aliases = 0_u64;
        for (account, send) in &self.senders {
            let (id, settings) = (account.id, &account.settings);
            let own = [&settings.address].into_iter().chain(&send.aliases);
            for (index, address) in own.enumerate() {
                let address = address.as_str().to_owned();
                let element = if index == 0 {
                    ("from", u64::try_from(id.0).unwrap_or_default())
                } else {
                    aliases += 1;
                    ("alias", aliases)
                };
                let mark = address_mark(settings.symbol, settings.color, cx);
                let chosen = id == self.account && address == self.from;
                let from = address.clone();
                let pick = cx.listener(move |this: &mut Self, _, window, cx| {
                    this.pick_sender(id, from.clone(), window, cx);
                });
                chips.push(SenderChip::new(element, mark, address, pick).chosen(chosen));
            }
        }
        form_block(
            strings::FROM.get(),
            div().flex().flex_wrap().gap(px(6.)).children(chips),
        )
    }

    fn head(&self, cx: &mut Context<Self>) -> AnyElement {
        let more = (!self.copies_shown).then(|| {
            let show = cx.listener(|this: &mut Self, _, window, cx| this.show_copies(window, cx));
            Link::new("show-copies", strings::SHOW_COPIES.get(), show)
        });
        let to = div()
            .flex()
            .items_start()
            .gap(px(10.))
            .child(div().flex_1().min_w_0().child(self.to.clone()))
            .children(more);
        let copies = self.copies_shown.then(|| {
            [
                form_block(strings::CC, self.cc.clone()),
                form_block(strings::BCC, self.bcc.clone()),
            ]
        });
        let subject = strings::SUBJECT.get();
        let subject = TextField::new("compose-subject", subject, &self.subject).bare();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .child(self.senders(cx))
            .child(form_block(strings::TO.get(), to))
            .children(copies.into_iter().flatten())
            .child(form_row(strings::SUBJECT.get(), subject))
            .into_any_element()
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = theme::current(cx);
        let (line, radius, muted) = (theme.colors.line, theme.radii.control, theme.colors.muted);
        let content = match &self.preview {
            None => TextArea::new("compose-text", strings::TEXT_HINT, &self.text)
                .tab_leaves()
                .into_any_element(),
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
        let awaits = cx.listener(|this: &mut Self, _, _, cx| this.toggle_awaits(cx));
        let label = strings::AWAIT_REPLY.get();
        let awaits = CheckRow::new("await-reply", label, self.awaits_reply, awaits).inline();
        let left = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(bar)
            .child(awaits)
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let head = self.head(cx);
        let body = self.body(cx);
        let files = self.files_area(cx);
        let foot = self.foot(cx);
        let theme = theme::current(cx);
        div()
            .id("composer")
            .test_support()
            .key_context("Composer")
            .on_action(cx.listener(|this: &mut Self, _: &Bold, window, cx| {
                this.bold(window, cx);
            }))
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
            .children(files)
            .child(foot)
            .on_drop(
                cx.listener(|this: &mut Self, dropped: &ExternalPaths, _, cx| {
                    this.add_paths(dropped.paths(), cx);
                }),
            )
            // Before the field with the keyboard, which would only paste text.
            .capture_action(cx.listener(|this: &mut Self, _: &Paste, _, cx| {
                if this.paste_files(cx) {
                    cx.stop_propagation();
                }
            }))
    }
}
