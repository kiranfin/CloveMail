//! Writing the draft to the database while it is typed, and asking for the server copy.

use std::time::Duration;

use clove_core::compose::{Draft, DraftId, resigned};
use clove_store::MailStore;
use gpui_kit::Context;

use super::{Composer, ComposerEvent};

/// After a change this long passes before it is written, so that a killed app loses less
/// than two seconds of typing.
const SAVE_AFTER: Duration = Duration::from_secs(1);
/// The server copy is renewed at most this often while the mail is written.
const UPLOAD_AFTER: Duration = Duration::from_mins(1);

/// What closing a composer leaves to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Closed {
    Nothing,
    /// The server copy is older than what was saved.
    Upload(DraftId),
    /// It was emptied, and is thrown away.
    Discarded,
}

/// How writing the draft went.
#[derive(Default)]
pub(super) struct Saving {
    /// When it was last written, in seconds since 1970.
    pub(super) at: Option<i64>,
    pub(super) failed: bool,
    /// The server does not have it.
    pub(super) only_here: bool,
    /// The server's copy is older than the saved draft.
    server_stale: bool,
}

impl Saving {
    /// A draft that is opened, whose server copy may be `server_stale`.
    pub(super) fn of(server_stale: bool) -> Self {
        Self {
            server_stale,
            ..Self::default()
        }
    }
}

/// Which timers run.
#[derive(Default)]
pub(super) struct Waiting {
    save: bool,
    upload: bool,
}

/// Whether the two differ in more than where the cursor stands.
fn differs(one: &Draft, other: &Draft) -> bool {
    let mut other = other.clone();
    other.cursor = one.cursor;
    *one != other
}

impl Composer {
    /// Something was typed: it is written soon.
    pub(super) fn changed(&mut self, cx: &mut Context<Self>) {
        if self.waiting.save {
            return;
        }
        self.waiting.save = true;
        cx.spawn(async move |composer, cx| {
            cx.background_executor().timer(SAVE_AFTER).await;
            // The composer is gone if it was closed, and closing saved it.
            let _ = composer.update(cx, |this, cx| {
                this.waiting.save = false;
                this.save(cx);
            });
        })
        .detach();
    }

    /// Writes what changed since the last time. A mail with nothing in it is not kept until
    /// it was once.
    pub(crate) fn save(&mut self, cx: &mut Context<Self>) {
        let draft = self.gather(cx);
        if draft == self.written || (self.id.is_none() && self.untouched(&draft)) {
            return;
        }
        let now = jiff::Timestamp::now().as_second();
        let written = MailStore::open(&self.database)
            .and_then(|mut store| store.save_draft(self.id, &draft, now));
        match written {
            Ok(Some(id)) => {
                if self.id.is_none() || differs(&draft, &self.written) {
                    self.saving.server_stale = true;
                }
                self.id = Some(id);
                self.written = draft;
                self.saving.at = Some(now);
                self.saving.failed = false;
                self.upload_later(cx);
            }
            Ok(None) => self.saving.failed = true,
            Err(error) => {
                tracing::warn!(%error, "a draft was not saved");
                self.saving.failed = true;
            }
        }
        cx.emit(ComposerEvent::Changed);
        cx.notify();
    }

    /// Writes the mail as it is now, also one that would not be kept yet. Returns what was
    /// written, to be sent.
    pub(crate) fn save_to_send(&mut self, cx: &mut Context<Self>) -> Option<(DraftId, Draft)> {
        let draft = self.gather(cx);
        if self.id.is_none() || draft != self.written {
            let now = jiff::Timestamp::now().as_second();
            let written = MailStore::open(&self.database)
                .and_then(|mut store| store.save_draft(self.id, &draft, now));
            let written = written.inspect_err(|error| {
                tracing::warn!(%error, "a draft was not saved");
            });
            self.id = Some(written.ok().flatten()?);
            self.written = draft;
        }
        Some((self.id?, self.written.clone()))
    }

    /// Whether there is nothing in it but what the app put there itself.
    fn blank(&self, draft: &Draft) -> bool {
        let mut draft = draft.clone();
        if let Some(text) = resigned(&draft.text, &self.signature(), "") {
            draft.text = text;
        }
        draft.is_empty()
    }

    /// A mail that was never saved and has nothing worth keeping yet.
    fn untouched(&self, draft: &Draft) -> bool {
        self.blank(draft) || !differs(draft, &self.written)
    }

    fn upload_later(&mut self, cx: &mut Context<Self>) {
        if self.waiting.upload || !self.saving.server_stale {
            return;
        }
        self.waiting.upload = true;
        cx.spawn(async move |composer, cx| {
            cx.background_executor().timer(UPLOAD_AFTER).await;
            // The composer is gone if it was closed, and closing asked for the upload.
            let _ = composer.update(cx, |this, cx| {
                this.waiting.upload = false;
                if let Some(id) = this.id.filter(|_| this.saving.server_stale) {
                    this.saving.server_stale = false;
                    cx.emit(ComposerEvent::Upload(id));
                }
            });
        })
        .detach();
    }

    /// How the last upload went. A failed one is tried again with the next change.
    pub(crate) fn uploaded(&mut self, done: bool, cx: &mut Context<Self>) {
        self.saving.only_here = !done;
        self.saving.server_stale |= !done;
        cx.notify();
    }

    /// Saves for the last time. An emptied draft is thrown away.
    pub(crate) fn close(&mut self, cx: &mut Context<Self>) -> Closed {
        self.save(cx);
        let Some(id) = self.id else {
            return Closed::Nothing;
        };
        if self.blank(&self.gather(cx)) {
            let gone = MailStore::open(&self.database).and_then(|mut s| s.discard_draft(id));
            if let Err(error) = gone {
                tracing::warn!(%error, "an empty draft stays");
            }
            return Closed::Discarded;
        }
        if self.saving.server_stale {
            Closed::Upload(id)
        } else {
            Closed::Nothing
        }
    }

    /// The subject as it stands in the field, for the tab.
    pub(crate) fn title(&self, cx: &gpui_kit::App) -> gpui_kit::SharedString {
        self.subject.read(cx).value()
    }

    /// Whether the last try to write it failed.
    pub(crate) fn unsaved(&self) -> bool {
        self.saving.failed
    }

    /// Whether there is nothing in it that would be missed: it is empty, or an answer
    /// that was never touched.
    pub(crate) fn nothing_to_lose(&self, cx: &Context<Self>) -> bool {
        let draft = self.gather(cx);
        self.blank(&draft) || (self.id.is_none() && self.untouched(&draft))
    }
}
