//! One mail below its head: what matters in it, its files and what it says.

use std::{rc::Rc, sync::Arc};

use clove_core::{mail::Attachment, mail::file_size, shown_line};
use clove_ui::{
    components::{
        Follow, MailView, Touch, icon,
        phone::{round_button, sp, wide_button},
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, App, Context, FontWeight, Image, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, base::Button,
    base::TestSupportExt as _, div, px,
};

use super::{
    Phone,
    frame::Room,
    mails::part,
    opened::{Asked, Shown, State, Web},
};
use crate::nav::Sheet;

/// The text of a mail on the phone, in sizes of the 14 that the PC draws it in.
const LARGER: f32 = 17. / 14.;
/// The room left and right of the page.
const SIDES: f32 = 20.;

impl Phone {
    fn glance(shown: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let sentences = shown.letter.glance.iter().enumerate();
        let sentences: Vec<_> = sentences
            .map(|(at, sentence)| {
                let words = format!("„{}“", shown_line(&sentence.text));
                let jump = Self::tap(cx, move |this, _, cx| this.jump_to(at, cx));
                Button::new(("sentence", at))
                    .focusable(false)
                    .accessibility_label(words.clone())
                    .on_click(move |_, window, cx| jump(window, cx))
                    .w_full()
                    .justify_start()
                    .text_size(sp(16.))
                    .child(div().w_full().child(words))
            })
            .collect();
        div()
            .id("glance")
            .test_support()
            .mt(px(18.))
            .px(px(16.))
            .py(px(14.))
            .rounded(px(22.))
            .bg(c.selection)
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .text_size(sp(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c.accent)
                    .child(strings::PHONE_GLANCE.get()),
            )
            .children(sentences)
            .into_any_element()
    }

    fn attachment(file: &Attachment, cx: &mut Context<Self>) -> AnyElement {
        let colors = theme::current(cx).colors.clone();
        let (part, name) = (file.part, file.name.clone());
        let decimal = strings::DECIMAL_SIGN.get().chars().next().unwrap_or('.');
        let size = file_size(file.size, decimal);
        let shown = shown_line(&file.name).into_owned();
        let open = Self::tap(cx, move |this, _, cx| this.open_file(part, cx));
        let save = Self::tap(cx, move |this, _, cx| this.save_file(part, cx));
        let number = u64::from(part);
        let words = div()
            .flex_1()
            .min_w_0()
            .child(div().truncate().child(shown.clone()))
            .child(
                div()
                    .text_size(sp(13.))
                    .text_color(colors.muted)
                    .child(size),
            );
        let row = Button::new(("open-file", number))
            .focusable(false)
            .accessibility_label(format!("{} {name}", strings::OPEN_FILE.get()))
            .on_click(move |_, window, cx| open(window, cx))
            .flex_1()
            .min_w_0()
            .justify_start()
            .gap(px(12.))
            .child(
                div()
                    .size(px(40.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(13.))
                    .bg(colors.control)
                    .child(icon("clip", colors.text).size(px(20.))),
            )
            .child(words);
        div()
            .mt(px(14.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(row)
            .child(round_button(
                ("save-file", number),
                "download",
                strings::SAVE_FILE,
                44.,
                false,
                save,
                cx,
            ))
            .into_any_element()
    }

    /// One line between the sender and the text, about the pictures or the spam folder.
    fn note_line(
        glyph: &str,
        words: strings::Text,
        action: Option<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        div()
            .id(("note-line", part(0)))
            .test_support()
            .mt(px(10.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .w(px(40.))
                    .flex_shrink_0()
                    .flex()
                    .justify_center()
                    .child(icon(glyph, muted).size(px(20.))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(muted)
                    .child(words.get()),
            )
            .children(action)
            .into_any_element()
    }

    fn pictures_line(shown: &Shown, cx: &mut Context<Self>) -> Option<AnyElement> {
        if shown.letter.spam_folder {
            return Some(Self::note_line("spam", strings::SPAM_INERT, None, cx));
        }
        if shown.document.remote_pictures == 0 {
            return None;
        }
        let (words, action) = match shown.web {
            Web::Blocked => {
                let load = Self::tap(cx, |this, _, cx| this.load_pictures(cx));
                let button = wide_button("load", None, strings::PHONE_LOAD, false, load, cx);
                (strings::PHONE_BLOCKED, Some(button))
            }
            Web::Fetching => (strings::PICTURES_LOADING, None),
            Web::Fetched => {
                let missing = shown.document.remote_sources();
                if missing.iter().all(|one| shown.attached.contains_key(one)) {
                    return None;
                }
                (strings::PICTURES_MISSING, None)
            }
        };
        Some(Self::note_line("image", words, action, cx))
    }

    /// What a finger does in the text of a mail.
    fn touch(&self, width: f32, cx: &Context<Self>) -> Touch {
        let view = cx.entity().downgrade();
        let ask = move |asked: Asked, cx: &mut App| {
            // The view is gone only when the app is.
            let _ = view.update(cx, |this, cx| this.ask(asked, cx));
        };
        let (link, held, picture) = (ask.clone(), ask.clone(), ask);
        let follow: Follow = Rc::new(move |to: &str, _: &mut Window, cx: &mut App| {
            link(Asked::Link(to.to_owned()), cx);
        });
        Touch {
            width,
            larger: LARGER * self.device.text_scale,
            follow,
            hold: Rc::new(move |words, _, cx| held(Asked::Paragraph(words), cx)),
            enlarge: Rc::new(move |image: Arc<Image>, _, cx| picture(Asked::Picture(image), cx)),
        }
    }

    /// Brings up the sheet about something in the mail.
    pub(super) fn ask(&mut self, asked: Asked, cx: &mut Context<Self>) {
        if let Some(opened) = &mut self.opened {
            opened.asked = Some(asked);
            self.nav.sheet = Some(Sheet::Asked);
            self.changed(cx);
        }
    }

    /// The text of the mail, with what is marked in it.
    fn text(&self, shown: &Shown, width: f32, cx: &mut Context<Self>) -> AnyElement {
        if shown.document.blocks.is_empty() {
            let muted = theme::current(cx).colors.muted;
            let none = div().mt(px(14.)).text_color(muted);
            return none.child(strings::NO_TEXT.get()).into_any_element();
        }
        let inert = shown.letter.spam_folder;
        // In the spam folder no picture is shown, not even one the mail brought along.
        let attached = if inert {
            Rc::default()
        } else {
            Rc::clone(&shown.attached)
        };
        let light = self.opened.as_ref().is_some_and(|opened| opened.light);
        let view = MailView::new(Rc::clone(&shown.document), attached)
            .found(self.text_marks(shown, cx))
            .inert(inert)
            .light(light)
            .touch(self.touch(width, cx));
        let view = if shown.letter.html.is_some() {
            view
        } else {
            view.plain()
        };
        div()
            .id("mail-body")
            .test_support()
            .mt(px(14.))
            .child(view)
            .into_any_element()
    }

    fn letter(&self, shown: &Shown, width: f32, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut parts = vec![self.subject(shown, cx), self.sender(shown, cx)];
        if !shown.letter.glance.is_empty() {
            parts.push(Self::glance(shown, cx));
        }
        for file in &shown.letter.files {
            parts.push(Self::attachment(file, cx));
        }
        parts.extend(Self::pictures_line(shown, cx));
        parts.push(self.text(shown, width, cx));
        parts
    }

    /// What stands in place of a mail that is not there, and a way to try again.
    fn waiting(words: String, again: Option<i64>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let muted = theme::current(cx).colors.muted;
        let retry = again.map(|key| {
            let run = Self::tap(cx, move |this, _, cx| {
                this.open_mail(key, cx);
                cx.notify();
            });
            wide_button("retry", None, strings::PHONE_RETRY, false, run, cx)
        });
        let said = div().text_color(muted).child(words).into_any_element();
        std::iter::once(said).chain(retry).collect()
    }

    pub(super) fn reader_page(
        &self,
        key: i64,
        room: Room,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let width = f32::from(window.viewport_size().width) - 2. * SIDES;
        let opened = self.opened.as_ref().filter(|opened| opened.key == key);
        let content = match opened.map(|opened| &opened.state) {
            Some(State::Ready(shown)) => self.letter(shown, width, cx),
            Some(State::Gone) => Self::waiting(strings::PHONE_GONE.get().into(), None, cx),
            Some(State::Failed(error)) => {
                let why =
                    clove_flow::status::sync_status(Some(clove_sync::SyncState::Failed(*error)));
                let words = format!("{}. {why}", strings::PHONE_NOT_LOADED.get());
                Self::waiting(words, Some(key), cx)
            }
            Some(State::Loading) | None => {
                Self::waiting(strings::PHONE_LOADING.get().into(), None, cx)
            }
        };
        let body = div()
            .id(("reader", part(key)))
            .test_support()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(SIDES))
            .pt(px(12.))
            .pb(px(120.) + room.low)
            .children(content);
        let body = match opened {
            Some(opened) => body.track_scroll(&opened.scroll),
            None => body,
        };
        div()
            .size_full()
            .pt(room.top + px(4.))
            .flex()
            .flex_col()
            .child(Self::reader_top(key, cx))
            .child(body)
            .into_any_element()
    }
}
