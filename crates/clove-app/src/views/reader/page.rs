//! How the reader looks: heading, sender, what is blocked, the mail and the way to its
//! original. And what stands there while there is no mail.

use std::rc::Rc;

use clove_core::{mail::Account, shown_line};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Window, base::TestSupportExt as _, div, px,
};
use jiff::ZonedDateTime;

use super::{Opened, Reader, SpamState, State, Web};
use crate::{
    components::{
        ActionButton, ButtonKind, Cascade, InMail, Late, Link, MailView, Scrolled, TextButton,
        address_mark, avatar, banner, failure_screen, icon, marked_each, said, state_screen, told,
    },
    strings, theme,
    views::inbox::long_date,
};

fn or(words: &str, none: strings::Text) -> SharedString {
    if words.is_empty() {
        none.into()
    } else {
        words.to_owned().into()
    }
}

/// Name and address of the sender, and the address the mail came to.
fn people(opened: &Opened, account: &Account, cx: &Context<Reader>) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    let from = &opened.letter.from;
    let name = or(from.shown_as(), strings::NO_SENDER);
    // The name says what the sender likes, so the address stands beside it.
    let address = (!from.name().is_empty()).then(|| from.address().to_owned());
    let first = div()
        .flex()
        .flex_wrap()
        .gap_x(px(8.))
        .child(said(name).font_weight(FontWeight::SEMIBOLD))
        .children(address.map(|address| said(address).text_color(muted)));
    let settings = &account.settings;
    let others = match opened.letter.others {
        0 => None,
        count => Some(said(format!("+{count} {}", strings::MORE_RECIPIENTS))),
    };
    let second = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_color(muted)
        .child(said(strings::MAIL_TO.get()))
        .child(address_mark(settings.symbol, settings.color, cx).size(px(14.)))
        .child(said(settings.address.as_str().to_owned()))
        .children(others);
    let both = div().flex_1().min_w_0().child(first).child(second);
    let date = long_date(opened.letter.received, &ZonedDateTime::now());
    div()
        .flex()
        .gap(px(12.))
        .child(avatar(from.shown_as(), cx))
        .child(both)
        .child(said(date).flex_shrink_0().text_color(muted))
        .into_any_element()
}

/// What is said about pictures from the web, if the mail has any.
fn web_line(opened: &Opened, cx: &mut Context<Reader>) -> Option<AnyElement> {
    if opened.document.remote_pictures == 0 {
        return None;
    }
    let (text, action) = match opened.web {
        Web::Blocked => {
            let load = cx.listener(|this: &mut Reader, _, _, cx| this.load_pictures(cx));
            let load = Link::new("load-pictures", strings::LOAD_PICTURES.get(), load);
            (strings::PICTURES_BLOCKED, Some(load.into_any_element()))
        }
        Web::Fetching => (strings::PICTURES_LOADING, None),
        Web::Fetched => {
            let missing = opened.document.remote_sources();
            if missing.iter().all(|a| opened.attached.contains_key(a)) {
                return None;
            }
            (strings::PICTURES_MISSING, None)
        }
    };
    Some(banner("pictures-line", "image", text.get(), action, cx))
}

/// The mail itself.
fn body(
    opened: &Opened,
    (inert, light): (bool, bool),
    found: InMail,
    cx: &Context<Reader>,
) -> AnyElement {
    if opened.document.blocks.is_empty() {
        let muted = theme::current(cx).colors.muted;
        return said(strings::NO_TEXT.get())
            .text_color(muted)
            .into_any_element();
    }
    // In the spam folder no picture is shown, not even one the mail brought along.
    let attached = if inert {
        Rc::default()
    } else {
        Rc::clone(&opened.attached)
    };
    let view = MailView::new(Rc::clone(&opened.document), attached);
    let view = view.found(found).inert(inert).light(light);
    if opened.letter.html.is_some() {
        view.into_any_element()
    } else {
        view.plain().into_any_element()
    }
}

impl Reader {
    /// The subject, with the words that are looked for.
    fn subject(&self, opened: &Opened, cx: &Context<Self>) -> AnyElement {
        let subject = or(&opened.letter.subject, strings::NO_SUBJECT);
        let (finding, current) = self.subject_marks(cx);
        // The same cleaning as `said` does, so that the places fit.
        let subject = SharedString::from(shown_line(&subject).into_owned());
        let ranges = finding.in_text(&subject);
        let text = if ranges.is_empty() {
            said(subject)
        } else {
            let colors = &theme::current(cx).colors;
            let looks = ranges.into_iter().enumerate();
            let looks = looks.map(|(at, range)| (range, colors.found(current == Some(at))));
            let id = gpui_kit::ElementId::Name("reader-subject".into());
            told(div().id(id), subject.clone()).child(marked_each(subject, looks.collect()))
        };
        text.text_size(px(19.))
            .line_height(px(26.))
            .font_weight(FontWeight::SEMIBOLD)
            .into_any_element()
    }

    /// What the spam filter says above the mail, with the way to contradict it.
    fn spam_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let text = match self.spam {
            SpamState::Clean => return None,
            SpamState::Marked => strings::SPAM_REASON,
            SpamState::Folder => strings::SPAM_INERT,
        };
        let no = cx.listener(|this: &mut Self, _, _, cx| this.say_no_spam(cx));
        let no = Link::new("not-spam", strings::NOT_SPAM.get(), no).into_any_element();
        Some(banner("spam-line", "spam", text.get(), Some(no), cx))
    }

    /// Switches a mail with colors of its own between light and dark, in a dark scheme.
    fn light_button(&self, opened: &Opened, cx: &mut Context<Self>) -> Option<AnyElement> {
        if opened.letter.html.is_none() || theme::current(cx).colors.is_light() {
            return None;
        }
        let (text, hint) = if self.light {
            (strings::SHOW_DARK, strings::SHOW_DARK_HINT)
        } else {
            (strings::SHOW_LIGHT, strings::SHOW_LIGHT_HINT)
        };
        let switch = cx.listener(|this: &mut Self, _, _, cx| this.switch_light(cx));
        let button = TextButton::new("mail-light", text.get(), hint.get(), switch).icon("look");
        Some(div().child(button).into_any_element())
    }

    fn page(
        &self,
        opened: &Opened,
        account: &Account,
        parts: Cascade,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let inert = self.spam == SpamState::Folder;
        let original = (opened.letter.html.is_some() && !inert).then(|| {
            let open = cx.listener(|this: &mut Self, _, _, cx| this.open_original(cx));
            let text = strings::OPEN_ORIGINAL.get();
            let hint = strings::OPEN_ORIGINAL_HINT.get();
            let button = TextButton::new("open-original", text, hint, open).icon("external");
            div().child(button)
        });
        let ask = cx.listener(|this: &mut Self, _, _, cx| this.ask_rule(cx));
        let text = strings::FROM_MAIL.get();
        let rule = TextButton::new("rule-from-mail", text, text, ask);
        let trouble = self
            .trouble
            .map(|text| banner("reader-trouble", "warn", text.get(), None, cx));
        div()
            .id("reader-mail")
            .test_support()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(20.))
            .child(parts.part(0, self.subject(opened, cx)))
            .child(parts.part(2, people(opened, account, cx)))
            .children(self.spam_line(cx))
            .children((!inert).then(|| web_line(opened, cx)).flatten())
            .children(trouble)
            .children(self.glance_card(opened, cx).map(|card| parts.part(4, card)))
            .child(parts.part(
                6,
                body(opened, (inert, self.light), self.text_marks(opened, cx), cx),
            ))
            .children(self.saving_line(cx))
            .child(
                parts.part(
                    8,
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.))
                        .children(Self::chips(&opened.letter.files, cx))
                        .children(self.light_button(opened, cx))
                        .children(original)
                        .children(self.links_button(opened, cx))
                        .child(div().child(rule)),
                ),
            )
            .into_any_element()
    }

    fn content(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let none = Vec::<SharedString>::new();
        match (&self.state, &self.shown) {
            (State::Ready(opened), Some((key, account))) => {
                // A place of its own for each mail, so that every one starts at its top.
                let number = u64::try_from(key.0).unwrap_or_default();
                let parts = Cascade::of("mail-in", number, window, cx);
                let page = self.page(opened, account, parts, cx);
                let id = ("reader-scroll", number);
                Scrolled::tracked(id, div().child(page), &self.scroll)
                    .flex_1()
                    .min_h_0()
                    .into_any_element()
            }
            (State::Loading, _) => {
                let heading = strings::LOADING_MAIL;
                let screen = state_screen("reader-loading", None, heading, none, Vec::new(), cx);
                Late::new("reader-late", screen).into_any_element()
            }
            (State::Failed(reason), _) => {
                let again = cx.listener(|this: &mut Self, _, _, cx| this.reload(cx));
                let label = strings::TRY_AGAIN;
                let button = ActionButton::new("reader-again", label, ButtonKind::Secondary);
                let buttons = vec![button.on_click(again)];
                let details = [(*reason).into()];
                let heading = strings::MAIL_FAILED;
                failure_screen("reader-failed", None, heading, details, buttons, cx)
            }
            _ => {
                let muted = theme::current(cx).colors.muted;
                let sign = icon("inbox", muted).size(px(40.)).into_any_element();
                let heading = strings::PICK_A_MAIL;
                state_screen("reader-none", Some(sign), heading, none, Vec::new(), cx)
            }
        }
    }
}

impl Render for Reader {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.content(window, cx);
        let find = self.find_bar(cx);
        let theme = theme::current(cx);
        let ring = if self.focus.is_focused(window) {
            theme.colors.accent.into()
        } else {
            gpui_kit::transparent_black()
        };
        div()
            .id("reader")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .border_1()
            .border_color(ring)
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(theme.radii.panel))
            .bg(theme.colors.panel)
            .children(find)
            .child(content)
    }
}
