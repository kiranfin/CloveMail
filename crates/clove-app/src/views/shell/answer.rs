//! Replying to the picked mail and forwarding it: a tab with the draft already filled in.
//! A mail saved without the headers an answer needs is fetched again first.

use clove_core::{
    compose::{Answer, Answered, Draft, answer, in_intro},
    mail::{AccountId, Attachment, Body, Mailbox, Message, MessageKey, ReplyHeaders},
    mail_html,
};
use clove_store::MailStore;
use gpui_kit::{Context, Window};
use jiff::tz::TimeZone;

use super::{Page, Shell};
use crate::{
    strings,
    views::{inbox::full_date, reader::reason},
};

/// What the database has for an answer.
enum Ready {
    Draft(Box<Draft>),
    /// A draft that forwards a mail with files, which have to come first.
    WithFiles(AccountId, MessageKey, Box<Draft>, Vec<Attachment>),
    /// The content or its headers are still missing.
    Unfetched(AccountId),
    /// The mail or every address is gone.
    Nothing,
}

fn person(mailbox: &Mailbox) -> String {
    let (name, address) = (in_intro(mailbox.name()), in_intro(mailbox.address()));
    if name.is_empty() {
        address
    } else {
        format!("{name} <{address}>")
    }
}

/// The words above the quote: who wrote it when, for a forwarded mail also what and to whom.
fn intro(kind: Answer, mail: &Message) -> String {
    let envelope = &mail.envelope;
    let date = full_date(envelope.received, &TimeZone::system());
    let from = person(&envelope.from);
    if kind != Answer::Forward {
        let (before, between) = (strings::QUOTE_DATE.get(), strings::QUOTE_WROTE.get());
        return format!("{before} {date} {between} {from}:");
    }
    let to: Vec<_> = envelope.to.iter().chain(&envelope.cc).map(person).collect();
    let lines = [
        (strings::FROM, from),
        (strings::DATE, date),
        (strings::SUBJECT, in_intro(&envelope.subject)),
        (strings::TO, to.join(", ")),
    ];
    let lines: Vec<_> = lines
        .iter()
        .map(|(label, value)| format!("{}: {value}", label.get()))
        .collect();
    format!("{}\n{}", strings::FORWARDED.get(), lines.join("\n"))
}

/// The words of a mail without any looks.
fn words(body: &Body) -> String {
    let plain = body.text.as_deref().filter(|text| !text.trim().is_empty());
    match (plain, &body.html) {
        (Some(text), _) => text.to_owned(),
        (None, Some(html)) => mail_html::parse(html).text(),
        (None, None) => String::new(),
    }
}

impl Shell {
    fn prepare(&self, kind: Answer, key: MessageKey) -> clove_store::Result<Ready> {
        let store = MailStore::open(&self.database)?;
        let Some(mail) = store.message(key)? else {
            return Ok(Ready::Nothing);
        };
        let body = store.body(key)?;
        let Some((body, headers)) = body.and_then(|body| {
            let headers: ReplyHeaders = body.headers.clone()?;
            Some((body, headers))
        }) else {
            return Ok(Ready::Unfetched(mail.account));
        };
        let (text, intro) = (words(&body), intro(kind, &mail));
        let answered = Answered {
            account: mail.account,
            envelope: &mail.envelope,
            headers: &headers,
            text: &text,
            intro: &intro,
        };
        let draft = answer(kind, &answered, &self.book.identities());
        let Some(draft) = draft.map(Box::new) else {
            return Ok(Ready::Nothing);
        };
        let files = match kind {
            Answer::Forward => store.attachments(key)?,
            Answer::Reply | Answer::ReplyAll => Vec::new(),
        };
        Ok(if files.is_empty() {
            Ready::Draft(draft)
        } else {
            Ready::WithFiles(mail.account, key, draft, files)
        })
    }

    /// Answers the mail picked in the inbox, while the inbox is on screen.
    pub(super) fn answer_picked(
        &mut self,
        kind: Answer,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let on_screen = self.page == Page::Inbox && self.writing.front.is_none();
        if !on_screen {
            return;
        }
        let Some((key, _)) = self.inbox.read(cx).picked() else {
            return;
        };
        self.answer_mail(kind, key, window, cx);
    }

    /// Answers a mail, fetching it first where that is needed.
    pub(super) fn answer_mail(
        &mut self,
        kind: Answer,
        key: MessageKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy() || self.writing.fetching {
            return;
        }
        match self.prepare(kind, key) {
            Ok(Ready::Unfetched(account)) => self.fetch_then_answer(kind, account, key, window, cx),
            prepared => self.open_answer(prepared, window, cx),
        }
    }

    fn open_answer(
        &mut self,
        prepared: clove_store::Result<Ready>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match prepared {
            Ok(Ready::Draft(mut draft)) => {
                self.sign(&mut draft);
                self.open_tab(None, *draft, false, window, cx);
            }
            Ok(Ready::WithFiles(account, key, mut draft, files)) => {
                self.sign(&mut draft);
                self.forward_files(account, key, *draft, files, window, cx);
            }
            // Still without its headers after fetching: it is gone on the server.
            Ok(Ready::Unfetched(_)) => self.tell(strings::MAIL_GONE, cx),
            Ok(Ready::Nothing) => {}
            Err(error) => {
                tracing::warn!(%error, "a mail cannot be answered");
                self.tell(strings::MAIL_UNREADABLE, cx);
            }
        }
    }

    fn fetch_then_answer(
        &mut self,
        kind: Answer,
        account: AccountId,
        key: MessageKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.writing.fetching = true;
        let loaded = self.book.servers().load(account, key);
        cx.spawn_in(window, async move |shell, cx| {
            let loaded = loaded.await;
            // The window is closing if the shell is gone.
            let _ = shell.update_in(cx, |this, window, cx| {
                this.writing.fetching = false;
                match loaded {
                    Ok(Ok(())) if !this.busy() => {
                        let prepared = this.prepare(kind, key);
                        this.open_answer(prepared, window, cx);
                    }
                    Ok(Ok(())) => {}
                    Ok(Err(error)) => this.tell(reason(error), cx),
                    // A dropped answer means the sync thread is gone.
                    Err(_) => this.tell(strings::MAIL_OFFLINE, cx),
                }
            });
        })
        .detach();
    }
}
