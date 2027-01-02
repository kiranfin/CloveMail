//! Looking through the open mail, and the way from a sentence of the card to its place.

use std::{cell::Cell, rc::Rc, time::Duration};

use clove_core::search::At;
use clove_ui::{
    components::{
        Finding, InMail, Spot, matches_in,
        phone::{FindTaps, find_bar},
        reveal_in,
    },
    strings,
};
use gpui_kit::{AnyElement, App, Context, SharedString, Window, point, px};

use super::{
    Phone,
    opened::{Jump, Shown},
};

/// How long the sentence that was jumped to stays marked.
const MARKED: Duration = Duration::from_secs(2);

impl Phone {
    /// Opens the field at the lower edge.
    pub(super) fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.nav.sheet = None;
        self.nav.finding = true;
        let field = self.find_field.clone();
        field.update(cx, |field, cx| {
            field.set_value("", window, cx);
            field.focus(window, cx);
        });
        self.step_to(0, cx);
        self.changed(cx);
    }

    pub(super) fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.nav.finding = false;
        window.focus(&self.focus, cx);
        self.changed(cx);
    }

    /// The words that are looked for, none while the field is closed or empty.
    fn finding(&self, cx: &App) -> Finding {
        let typed = self.find_field.read(cx).value();
        let typed = typed.trim();
        if !self.nav.finding || typed.is_empty() {
            return Finding::default();
        }
        Finding {
            words: Rc::from([typed.to_owned()]),
            at: At::Anywhere,
        }
    }

    fn current(&self) -> usize {
        self.opened.as_ref().map_or(0, |opened| opened.found.0)
    }

    /// How many matches the open mail has in its subject and in all.
    fn matches(&self, cx: &App) -> (usize, usize) {
        let Some(shown) = self.shown() else {
            return (0, 0);
        };
        let finding = self.finding(cx);
        let subject = finding.in_text(&shown.letter.subject).len();
        (subject, subject + matches_in(&shown.document, &finding))
    }

    /// Steps to the match at `to` and brings it into view.
    pub(super) fn step_to(&mut self, to: usize, cx: &mut Context<Self>) {
        let (subject, _) = self.matches(cx);
        let Some(opened) = &mut self.opened else {
            return;
        };
        // What is stepped to now takes over from a sentence of the card.
        opened.jump = None;
        opened.found.0 = to;
        // The subject stands at the top and needs no look at where its words are.
        opened.found.1.set(to >= subject);
        if to < subject {
            opened.scroll.set_offset(point(px(0.), px(0.)));
        }
        cx.notify();
    }

    /// One match on or back, from the last one round to the first.
    fn step(&mut self, on: bool, cx: &mut Context<Self>) {
        let (_, count) = self.matches(cx);
        if count == 0 {
            return;
        }
        let by = if on { 1 } else { count - 1 };
        self.step_to((self.current() + by) % count, cx);
    }

    pub(super) fn reader_find_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let (_, count) = self.matches(cx);
        let typed = !self.find_field.read(cx).value().trim().is_empty();
        let said: SharedString = match count {
            _ if !typed => SharedString::default(),
            0 => strings::FIND_NOTHING.get().into(),
            count => format!("{} {} {count}", self.current() + 1, strings::FIND_OF.get()).into(),
        };
        let taps = FindTaps {
            before: Self::tap(cx, |this, _, cx| this.step(false, cx)),
            next: Self::tap(cx, |this, _, cx| this.step(true, cx)),
            close: Self::tap(cx, Self::close_find),
        };
        find_bar(&self.find_field, said, taps, cx)
    }

    /// What is marked in the subject, and which match of it is stepped to.
    pub(super) fn subject_marks(&self, cx: &App) -> (Finding, Option<usize>) {
        let current = self.nav.finding.then(|| self.current());
        (self.finding(cx), current)
    }

    /// What is marked in the text of the mail.
    pub(super) fn text_marks(&self, shown: &Shown, cx: &App) -> InMail {
        let Some(opened) = &self.opened else {
            return InMail::default();
        };
        let finding = self.finding(cx);
        let jump = opened.jump.as_ref();
        let pending = match jump {
            Some(jump) => Some(Rc::clone(&jump.pending)),
            None => self.nav.finding.then(|| Rc::clone(&opened.found.1)),
        };
        InMail {
            before: finding.in_text(&shown.letter.subject).len(),
            finding,
            current: self.nav.finding.then_some(opened.found.0),
            spot: jump.map(|jump| jump.spot.clone()),
            reveal: pending.map(|pending| reveal_in(&opened.scroll, pending)),
        }
    }

    /// Scrolls to the sentence at `at` of the card and marks it for a moment.
    pub(super) fn jump_to(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(sentence) = self.shown().and_then(|shown| shown.letter.glance.get(at)) else {
            return;
        };
        let spot = Spot {
            paragraph: sentence.paragraph,
            range: sentence.range.clone(),
        };
        self.jumps += 1;
        let number = self.jumps;
        if let Some(opened) = &mut self.opened {
            opened.jump = Some(Jump {
                spot,
                pending: Rc::new(Cell::new(true)),
                number,
            });
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MARKED).await;
            // Gone with the app if that ended meanwhile.
            let _ = this.update(cx, |this, cx| {
                if let Some(opened) = &mut this.opened
                    && opened.jump.as_ref().is_some_and(|j| j.number == number)
                {
                    opened.jump = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
}
