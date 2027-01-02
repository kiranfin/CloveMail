//! Looking through a mail: how many matches it has, and bringing one into view.

use std::{cell::Cell, rc::Rc};

use clove_core::mail_html::Document;
use gpui_kit::{ScrollHandle, px};

use super::Reveal;
use crate::components::Finding;

/// How many matches the text of `mail` holds.
#[must_use]
pub fn matches_in(mail: &Document, finding: &Finding) -> usize {
    let paragraphs = mail.paragraphs().into_iter();
    paragraphs.map(|p| finding.in_text(&p.text()).len()).sum()
}

/// Scrolls `scroll` to a place in the mail, once each time `pending` is set.
#[must_use]
pub fn reveal_in(scroll: &ScrollHandle, pending: Rc<Cell<bool>>) -> Reveal {
    let scroll = scroll.clone();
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
