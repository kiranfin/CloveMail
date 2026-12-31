//! Forwarding with files: those of the mail come along, or the whole mail goes as one.

use clove_core::{
    compose::{Answer, Answered, Draft, DraftFile, answer},
    mail::{AccountId, Attachment, MessageKey, ReplyHeaders},
};
use clove_store::{MailStore, Result};
use clove_sync::SyncError;
use gpui_kit::{App, Context, Window};

use super::{Page, Shell};
use crate::{strings, views::reader::reason};

/// A file that is fetched: what it is called, its type if that is known, and its content.
type Arrived = (String, Option<String>, Vec<u8>);

impl Shell {
    /// Whether there is a mail on screen to forward.
    pub(super) fn can_forward(&self, cx: &App) -> bool {
        let on_screen = self.page == Page::Inbox && self.writing.front.is_none();
        on_screen && self.inbox.read(cx).picked().is_some()
    }

    /// Opens a forwarding draft once the files of the mail are here.
    pub(super) fn forward_files(
        &mut self,
        account: AccountId,
        key: MessageKey,
        draft: Draft,
        files: Vec<Attachment>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let parts = files.iter().map(|file| file.part).collect();
        let fetched = self.book.servers().files(account, key, parts);
        let named = async move {
            let data = fetched.await.ok()?;
            Some(data.map(|data| {
                let files = files.into_iter().zip(data);
                files
                    .map(|(file, data)| (file.name, Some(file.media_type), data))
                    .collect()
            }))
        };
        self.open_with(draft, named, window, cx);
    }

    /// A mail with the picked one attached as it is.
    pub(super) fn forward_as_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_forward(cx) || self.busy() || self.writing.fetching {
            return;
        }
        let Some((key, _)) = self.inbox.read(cx).picked() else {
            return;
        };
        match self.attaching(key) {
            Ok(Some((account, mut draft, name))) => {
                self.sign(&mut draft);
                let fetched = self.book.servers().whole(account, key);
                let named = async move {
                    let raw = fetched.await.ok()?;
                    let kind = Some("message/rfc822".to_owned());
                    Some(raw.map(|raw| vec![(name, kind, raw)]))
                };
                self.open_with(draft, named, window, cx);
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(%error, "a mail cannot be forwarded");
                self.tell(strings::MAIL_UNREADABLE, cx);
            }
        }
    }

    /// The empty draft that forwards the mail `key`, and what the attached mail is called.
    fn attaching(&self, key: MessageKey) -> Result<Option<(AccountId, Draft, String)>> {
        let store = MailStore::open(&self.database)?;
        let Some(mail) = store.message(key)? else {
            return Ok(None);
        };
        let headers = ReplyHeaders::default();
        let answered = Answered {
            account: mail.account,
            envelope: &mail.envelope,
            headers: &headers,
            text: "",
            intro: "",
        };
        let Some(mut draft) = answer(Answer::Forward, &answered, &self.book.identities()) else {
            return Ok(None);
        };
        draft.text = String::new();
        draft.cursor = 0;
        let subject = mail.envelope.subject.trim().replace(['/', '\\'], "_");
        let subject = if subject.is_empty() {
            strings::ATTACHED_MAIL.get()
        } else {
            &subject
        };
        Ok(Some((mail.account, draft, format!("{subject}.eml"))))
    }

    /// Waits for the files, keeps them and opens the draft with them. Without all of them
    /// no draft opens, so that nothing goes out with a file missing.
    fn open_with(
        &mut self,
        mut draft: Draft,
        fetched: impl Future<Output = Option<std::result::Result<Vec<Arrived>, SyncError>>> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.writing.fetching = true;
        cx.spawn_in(window, async move |shell, cx| {
            let fetched = fetched.await;
            // The window is closing if the shell is gone.
            let _ = shell.update_in(cx, |this, window, cx| {
                this.writing.fetching = false;
                match fetched {
                    Some(Ok(files)) if !this.busy() => match this.keep(files) {
                        Ok(files) => {
                            draft.files = files;
                            this.open_tab(None, draft, false, window, cx);
                        }
                        Err(error) => {
                            tracing::warn!(%error, "the files of a mail cannot be kept");
                            this.tell(strings::MAIL_UNREADABLE, cx);
                        }
                    },
                    Some(Ok(_)) => {}
                    Some(Err(error)) => this.tell(reason(error), cx),
                    // A dropped answer means the sync thread is gone.
                    None => this.tell(strings::MAIL_OFFLINE, cx),
                }
            });
        })
        .detach();
    }

    pub(super) fn keep(&self, files: Vec<Arrived>) -> Result<Vec<DraftFile>> {
        let store = MailStore::open(&self.database)?;
        let kept = files
            .into_iter()
            .map(|(name, kind, data)| store.keep_file(&name, kind.as_deref(), &data));
        kept.collect()
    }
}
