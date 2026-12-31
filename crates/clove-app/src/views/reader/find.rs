//! Looking through the open mail, and the words of a search marked in it.

use std::{cell::Cell, rc::Rc};

use clove_core::search::{At, Field, SearchQuery};
use gpui_kit::{
    AnyElement, Context, Entity, FocusHandle, Focusable as _, InteractiveElement as _,
    IntoElement as _, KeyDownEvent, ParentElement as _, Styled as _, Subscription, Window, div,
    point, px,
};

use super::{Opened, Reader, State};
use crate::{
    components::{FieldEvent, FieldState, FindBar, Finding, InMail, Reveal, field_state},
    strings,
};

/// The field that looks through the open mail.
pub(super) struct Find {
    field: Entity<FieldState>,
    /// Which match is stepped to.
    current: usize,
    /// Set until that match was brought into view.
    pending: Rc<Cell<bool>>,
    /// Where the keyboard was before.
    back: Option<FocusHandle>,
    _typed: Subscription,
}

/// What is marked in the subject and in the text of a mail.
struct Marked {
    subject: Finding,
    text: Finding,
}

impl Reader {
    /// The words of a search, to be marked in whatever mail is open.
    pub(crate) fn searched(&mut self, query: &SearchQuery, cx: &mut Context<Self>) {
        let words = |field| Finding {
            words: Rc::from(query.marked_in(field)),
            at: At::WordStart,
        };
        self.searched = (words(Field::Subject), words(Field::Anywhere));
        cx.notify();
    }

    /// Opens the field, or goes back into it. Without a mail there is nothing to look
    /// through.
    pub(crate) fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.state, State::Ready(_)) {
            return;
        }
        if let Some(find) = &self.find {
            find.field.focus_handle(cx).focus(window, cx);
            return;
        }
        let back = window.focused(cx);
        let field: Entity<FieldState> = field_state(strings::FIND_IN_MAIL, false, window, cx);
        let typed = cx.subscribe(&field, |this, _, event, cx| {
            if matches!(event, FieldEvent::Change) {
                this.step_to(0, cx);
            }
        });
        field.focus_handle(cx).focus(window, cx);
        self.find = Some(Find {
            field,
            current: 0,
            pending: Rc::default(),
            back,
            _typed: typed,
        });
        cx.notify();
    }

    fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(back) = self.find.take().and_then(|find| find.back) {
            back.focus(window, cx);
        }
        cx.notify();
    }

    /// The words of the field if something is typed, else those of the search.
    fn marked(&self, cx: &gpui_kit::App) -> Marked {
        let typed = self.find.as_ref().map(|find| find.field.read(cx).value());
        match typed.filter(|typed| !typed.trim().is_empty()) {
            Some(typed) => {
                let finding = Finding {
                    words: Rc::from([typed.to_string()]),
                    at: At::Anywhere,
                };
                Marked {
                    subject: finding.clone(),
                    text: finding,
                }
            }
            None => Marked {
                subject: self.searched.0.clone(),
                text: self.searched.1.clone(),
            },
        }
    }

    /// How many matches the open mail has, the subject's first.
    fn matches(&self, cx: &gpui_kit::App) -> (usize, usize) {
        let State::Ready(opened) = &self.state else {
            return (0, 0);
        };
        let marked = self.marked(cx);
        let subject = marked.subject.in_text(&opened.letter.subject).len();
        let paragraphs = opened.document.paragraphs().into_iter();
        let text = paragraphs.map(|p| marked.text.in_text(&p.text()).len());
        (subject, subject + text.sum::<usize>())
    }

    /// Steps to the match at `to` and brings it into view.
    fn step_to(&mut self, to: usize, cx: &mut Context<Self>) {
        let (subject, _) = self.matches(cx);
        let Some(find) = &mut self.find else {
            return;
        };
        // What is stepped to now takes over from a sentence of the card.
        self.jump = None;
        find.current = to;
        find.pending.set(true);
        // The subject stands at the top and needs no look at where its words are.
        if to < subject {
            find.pending.set(false);
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        cx.notify();
    }

    /// One match on or back, from the last one round to the first.
    fn step(&mut self, on: bool, cx: &mut Context<Self>) {
        let (_, count) = self.matches(cx);
        let Some(find) = &self.find else {
            return;
        };
        if count == 0 {
            return;
        }
        let next = if on {
            (find.current + 1) % count
        } else {
            (find.current + count - 1) % count
        };
        self.step_to(next, cx);
    }

    /// Scrolls to a place in the mail, once each time `pending` is set.
    fn reveal(&self, pending: Rc<Cell<bool>>) -> Reveal {
        let scroll = self.scroll.clone();
        Rc::new(move |height, window, _| {
            if !pending.replace(false) {
                return;
            }
            let view = scroll.bounds();
            if height < view.top() + px(60.) || height > view.bottom() - px(40.) {
                let mut offset = scroll.offset();
                offset.y -= height - (view.top() + view.size.height / 3.);
                scroll.set_offset(offset);
                window.request_animation_frame();
            }
        })
    }

    /// What is marked in the subject, and which match of it is stepped to.
    pub(super) fn subject_marks(&self, cx: &gpui_kit::App) -> (Finding, Option<usize>) {
        let current = self.find.as_ref().map(|find| find.current);
        (self.marked(cx).subject, current)
    }

    /// What is marked in the text of the mail, below a subject with `before` matches.
    pub(super) fn text_marks(&self, opened: &Opened, cx: &gpui_kit::App) -> InMail {
        let marked = self.marked(cx);
        let jumped = self.jumped();
        let pending = jumped.as_ref().map(|(_, pending)| Rc::clone(pending));
        let pending = pending.or_else(|| Some(Rc::clone(&self.find.as_ref()?.pending)));
        InMail {
            before: marked.subject.in_text(&opened.letter.subject).len(),
            finding: marked.text,
            current: self.find.as_ref().map(|find| find.current),
            spot: jumped.map(|(spot, _)| spot),
            reveal: pending.map(|pending| self.reveal(pending)),
        }
    }

    fn on_find_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => self.close_find(window, cx),
            "enter" => self.step(!event.keystroke.modifiers.shift, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// The bar in its own row above the mail, so that it never covers the subject.
    pub(super) fn find_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let find = self.find.as_ref()?;
        let (_, count) = self.matches(cx);
        let typed = !find.field.read(cx).value().trim().is_empty();
        let said = match count {
            _ if !typed => String::new(),
            0 => strings::FIND_NOTHING.get().to_owned(),
            count => format!("{} {} {count}", find.current + 1, strings::FIND_OF.get()),
        };
        // A click on an arrow leaves the keyboard in the field.
        let back = cx.listener(|this: &mut Self, _, window, cx| {
            this.open_find(window, cx);
            this.step(false, cx);
        });
        let on = cx.listener(|this: &mut Self, _, window, cx| {
            this.open_find(window, cx);
            this.step(true, cx);
        });
        let close = cx.listener(|this: &mut Self, _, window, cx| this.close_find(window, cx));
        let bar = FindBar::new(&find.field, said, count > 0, back, on, close);
        let bar = div()
            .flex()
            .flex_shrink_0()
            .justify_end()
            .pt(px(10.))
            .px(px(14.))
            .capture_key_down(cx.listener(|this: &mut Self, event, window, cx| {
                this.on_find_key(event, window, cx);
            }))
            .child(bar);
        Some(bar.into_any_element())
    }
}
