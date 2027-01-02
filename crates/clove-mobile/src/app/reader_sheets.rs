//! What rises over a mail: its menu, a paragraph, a file that is not opened and an enlarged
//! picture.

use std::sync::Arc;

use clove_core::{shown_line, shown_text};
use clove_ui::{
    components::phone::{sheet_line, sp},
    strings, theme,
};
use gpui_kit::{
    AnyElement, ClipboardItem, Context, Image, InteractiveElement as _, IntoElement as _,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    base::TestSupportExt as _, div, img, px,
};

use super::{Phone, opened::Asked};
use crate::nav::Sheet;

impl Phone {
    /// The menu of the mail that is read.
    pub(super) fn reader_lines(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(shown) = self.shown() else {
            return Vec::new();
        };
        let find = Self::tap(cx, Self::open_find);
        let mut lines = vec![sheet_line(
            "sheet-find",
            "search",
            strings::FIND_IN_MAIL,
            false,
            find,
            cx,
        )];
        let inert = shown.letter.spam_folder;
        let count = shown.document.targets().len();
        if count > 0 && !inert {
            let open = Self::go(cx, |nav| nav.sheet = Some(Sheet::Links));
            let words = format!("{} ({count})", strings::LINKS.get());
            lines.push(sheet_line(
                "sheet-links",
                "external",
                words,
                false,
                open,
                cx,
            ));
        }
        let html = shown.letter.html.is_some();
        if html && !inert {
            let original = Self::tap(cx, |this, _, cx| this.open_original(cx));
            let words = strings::OPEN_ORIGINAL;
            lines.push(sheet_line(
                "sheet-original",
                "external",
                words,
                false,
                original,
                cx,
            ));
        }
        if html && !theme::current(cx).colors.is_light() {
            lines.push(self.light_line(cx));
        }
        lines.extend(Self::text_lines(shown.document.text().into(), cx));
        lines
    }

    /// Switches a mail with colors of its own between light and dark, in a dark scheme.
    fn light_line(&self, cx: &mut Context<Self>) -> AnyElement {
        let light = self.opened.as_ref().is_some_and(|opened| opened.light);
        let words = if light {
            strings::SHOW_DARK
        } else {
            strings::SHOW_LIGHT
        };
        let switch = Self::tap(cx, |this, _, cx| {
            if let Some(opened) = &mut this.opened {
                opened.light = !opened.light;
            }
            this.nav.sheet = None;
            this.changed(cx);
        });
        sheet_line("sheet-light", "look", words, false, switch, cx)
    }

    /// Copy and share for a piece of text.
    fn text_lines(words: SharedString, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let copied = words.clone();
        let copy = Self::tap(cx, move |this, _, cx| {
            let words = shown_text(&copied).into_owned();
            cx.write_to_clipboard(ClipboardItem::new_string(words));
            this.nav.sheet = None;
            this.say(strings::PHONE_COPIED.get(), cx);
            this.changed(cx);
        });
        let share = Self::tap(cx, move |this, _, cx| {
            this.device.desk.share(&shown_text(&words));
            this.nav.sheet = None;
            this.changed(cx);
        });
        [
            sheet_line(
                "sheet-copy",
                "type",
                strings::PHONE_COPY_MAIL,
                false,
                copy,
                cx,
            ),
            sheet_line(
                "sheet-share",
                "send",
                strings::PHONE_SHARE_MAIL,
                false,
                share,
                cx,
            ),
        ]
    }

    /// The title and the lines of the sheet about something tapped in the mail.
    pub(super) fn asked_sheet(&self, cx: &mut Context<Self>) -> Option<(String, Vec<AnyElement>)> {
        match self.opened.as_ref()?.asked.as_ref()? {
            Asked::Link(link) => Some(Self::link_sheet(link.clone(), cx)),
            Asked::Paragraph(words) => {
                let words = words.clone();
                let shown = shown_text(&words).into_owned();
                let quote = div()
                    .px(px(14.))
                    .pb(px(8.))
                    .text_size(sp(15.))
                    .line_clamp(4)
                    .child(shown)
                    .into_any_element();
                let lines = std::iter::once(quote).chain(Self::text_lines(words, cx));
                Some((strings::PHONE_PARAGRAPH.get().into(), lines.collect()))
            }
            &Asked::File(part) => {
                let name = shown_line(&self.file_name(part)?).into_owned();
                let words = div()
                    .px(px(14.))
                    .pb(px(12.))
                    .text_size(sp(16.))
                    .child(strings::FILE_BLOCKED.get())
                    .into_any_element();
                let save = Self::tap(cx, move |this, _, cx| this.save_file(part, cx));
                let cancel = Self::go(cx, |nav| nav.sheet = None);
                let lines = vec![
                    words,
                    sheet_line(
                        "sheet-save",
                        "download",
                        strings::PHONE_SAVE,
                        false,
                        save,
                        cx,
                    ),
                    sheet_line("sheet-cancel", "close", strings::CANCEL, false, cancel, cx),
                ];
                Some((name, lines))
            }
            Asked::Picture(_) => None,
        }
    }

    /// A picture at twice the width of the phone, to be moved about. A tap closes it.
    pub(super) fn enlarged(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.nav.sheet != Some(Sheet::Asked) {
            return None;
        }
        let Some(Asked::Picture(image)) = &self.opened.as_ref()?.asked else {
            return None;
        };
        let wide = window.viewport_size().width * 2.;
        let close = Self::go(cx, |nav| nav.sheet = None);
        let image: Arc<Image> = Arc::clone(image);
        Some(
            div()
                .id("enlarged")
                .test_support()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .bg(theme::current(cx).colors.bg)
                .occlude()
                .overflow_scroll()
                .on_click(move |_, window, cx| close(window, cx))
                .child(img(image).w(wide).flex_shrink_0())
                .into_any_element(),
        )
    }
}
