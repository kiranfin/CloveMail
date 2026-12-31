//! The sentences above the mail, and the way from one of them to its place in it.

use std::{cell::Cell, rc::Rc, time::Duration};

use clove_core::Glance;
use gpui_kit::{AnyElement, Context, IntoElement as _, SharedString};

use super::{Opened, Reader, SpamState, State};
use crate::{
    components::{GlanceCard, Spot},
    glancing,
};

/// How long the sentence that was jumped to stays marked.
const MARKED: Duration = Duration::from_secs(2);

/// The sentence the user asked to see in the mail.
pub(super) struct Jump {
    spot: Spot,
    /// Set until the sentence was brought into view.
    pending: Rc<Cell<bool>>,
    /// Tells one click from the next, so that an earlier one cannot end a later mark.
    number: u64,
}

impl Reader {
    /// Scrolls to the sentence at `at` of the card and marks it for a moment.
    fn jump_to(&mut self, at: usize, cx: &mut Context<Self>) {
        let State::Ready(opened) = &self.state else {
            return;
        };
        let Some(sentence) = opened.letter.glance.get(at) else {
            return;
        };
        self.jumps += 1;
        let number = self.jumps;
        self.jump = Some(Jump {
            spot: Spot {
                paragraph: sentence.paragraph,
                range: sentence.range.clone(),
            },
            pending: Rc::new(Cell::new(true)),
            number,
        });
        cx.spawn(async move |reader, cx| {
            cx.background_executor().timer(MARKED).await;
            // The window is closing if the reader is gone; then there is nothing to do.
            let _ = reader.update(cx, |this, cx| {
                if this.jump.as_ref().is_some_and(|jump| jump.number == number) {
                    this.jump = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// The sentence to mark, with what says that it still has to be brought into view.
    pub(super) fn jumped(&self) -> Option<(Spot, Rc<Cell<bool>>)> {
        let jump = self.jump.as_ref()?;
        Some((jump.spot.clone(), Rc::clone(&jump.pending)))
    }

    /// The card, if it is wanted, the mail has sentences and it is not taken for spam.
    pub(super) fn glance_card(&self, opened: &Opened, cx: &Context<Self>) -> Option<AnyElement> {
        let silent = self.spam != SpamState::Clean || glancing::get(cx) == Glance::Hidden;
        if silent || opened.letter.glance.is_empty() {
            return None;
        }
        let sentences = opened.letter.glance.iter();
        let sentences = sentences.map(|sentence| SharedString::from(sentence.text.clone()));
        let reader = cx.entity().downgrade();
        let card = GlanceCard::new(sentences, move |at, _, cx| {
            let _ = reader.update(cx, |this, cx| this.jump_to(at, cx));
        });
        Some(card.into_any_element())
    }
}
