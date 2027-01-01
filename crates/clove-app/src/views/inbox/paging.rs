//! The list starts with its newest rows and takes on more at its end. Only what is drawn is
//! held back: counts, keys and "all" go by every listed mail.

use std::time::Duration;

use gpui_kit::{Context, ScrollStrategy, Window};

use super::Inbox;

/// How many rows the list starts with, and how many more it takes on at its end.
pub(super) const PAGE: usize = 200;
/// How long the end of the list shows that it is loading. The mails are there already, the
/// moment only lets the step be seen.
const SHOWN_LOADING: Duration = Duration::from_millis(600);

impl Inbox {
    /// How many rows the list has now.
    pub(super) fn rows_shown(&self) -> usize {
        self.listed.len().min(self.room)
    }

    /// Whether some listed mails have no row yet. The list then ends in one that loads.
    pub(super) fn has_more(&self) -> bool {
        self.listed.len() > self.room
    }

    /// Takes on the next rows after a moment, or at once with reduced motion. Asked each
    /// time the loading row is drawn.
    pub(super) fn load_more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if cx.reduce_motion() {
            self.room += PAGE;
            // This is asked while the window draws, when a change is not seen.
            cx.defer_in(window, |_, _, cx| cx.notify());
        } else if self.loading.is_none() {
            self.loading = Some(cx.spawn(async move |inbox, cx| {
                cx.background_executor().timer(SHOWN_LOADING).await;
                // The window is closing if the inbox is gone.
                let _ = inbox.update(cx, |this, cx| {
                    this.room += PAGE;
                    this.loading = None;
                    cx.notify();
                });
            }));
        }
    }

    /// Brings a row into view, also one further down than the list has got.
    pub(super) fn scroll_to(&mut self, row: usize, strategy: ScrollStrategy) {
        if row >= self.room {
            self.room = (row + 1).next_multiple_of(PAGE);
            self.loading = None;
        }
        self.scroll.scroll_to_item(row, strategy);
    }

    /// Back to the top of another list, which starts small again.
    pub(super) fn scroll_to_start(&mut self) {
        self.room = PAGE;
        self.loading = None;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
    }
}
