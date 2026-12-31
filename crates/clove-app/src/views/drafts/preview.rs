//! The picked draft beside the list: subject, recipients, files and text, with the ways to
//! write on and to throw it away. Pictures from the web stay blocked.

use std::rc::Rc;

use clove_core::{
    mail::{AccountId, Mailbox, MessageKey, file_size},
    mail_html::Document,
};
use clove_store::{ListedDraft, SavedDraft};
use gpui_kit::{
    AnyElement, AppContext as _, AsyncApp, Context, FontWeight, InteractiveElement as _,
    IntoElement as _, ParentElement as _, SharedString, Styled as _, WeakEntity,
    base::TestSupportExt as _, div, px,
};

use super::{
    Drafts, Entry, Pick,
    read::{Found, read},
};
use crate::{
    components::{
        ActionButton, Appear, Attached, AttachmentChip, ButtonKind, Late, MailView, Scrolled,
        failure_screen, said, state_screen, surface,
    },
    strings, theme,
    views::{composer::written, reader::reason},
};

/// What a draft says.
pub(super) struct Letter {
    pub(super) subject: String,
    pub(super) to: Vec<Mailbox>,
    pub(super) cc: Vec<Mailbox>,
    pub(super) bcc: Vec<Mailbox>,
    /// Name and size of each.
    pub(super) files: Vec<(String, u64)>,
    pub(super) document: Document,
    pub(super) attached: Attached,
    /// It brings no colors of its own.
    pub(super) plain: bool,
}

/// A letter as it is drawn.
struct Ready {
    letter: Box<Letter>,
    document: Rc<Document>,
    attached: Rc<Attached>,
}

impl Ready {
    fn new(mut letter: Box<Letter>) -> Self {
        Self {
            document: Rc::new(std::mem::take(&mut letter.document)),
            attached: Rc::new(std::mem::take(&mut letter.attached)),
            letter,
        }
    }
}

/// How far the content of a draft of the server is.
enum State {
    Loading,
    Failed(strings::Text),
    Ready(Box<Ready>),
}

/// What there is of the picked draft.
pub(super) struct Preview {
    of: Pick,
    state: State,
}

fn here(saved: &SavedDraft) -> Box<Letter> {
    let draft = &saved.draft;
    let files = draft.files.iter();
    Box::new(Letter {
        subject: draft.subject.clone(),
        to: draft.to.clone(),
        cc: draft.cc.clone(),
        bcc: draft.bcc.clone(),
        files: files.map(|file| (file.name.clone(), file.size)).collect(),
        document: written(&draft.text),
        attached: Attached::default(),
        plain: true,
    })
}

/// Reads the draft of the server, and has it fetched if its content is missing.
async fn fetch(
    page: &WeakEntity<Drafts>,
    account: AccountId,
    key: MessageKey,
    cx: &mut AsyncApp,
) -> Result<Box<Letter>, strings::Text> {
    let Ok((database, servers)) = page.read_with(cx, |this, _| {
        (this.database.clone(), std::sync::Arc::clone(&this.servers))
    }) else {
        return Err(strings::MAIL_GONE);
    };
    let from_database = |cx: &mut AsyncApp| {
        let database = database.clone();
        let found = cx.background_spawn(async move { read(&database, key) });
        async move {
            found.await.map_err(|error| {
                tracing::warn!(%error, "a draft cannot be read");
                strings::MAIL_UNREADABLE
            })
        }
    };
    let mut found = from_database(cx).await?;
    if matches!(found, Found::Unloaded) {
        let loaded = servers.load(account, key).await;
        // A dropped answer means the sync thread is gone.
        loaded.map_err(|_| strings::MAIL_OFFLINE)?.map_err(reason)?;
        found = from_database(cx).await?;
    }
    match found {
        Found::Ready(letter) => Ok(letter),
        Found::Gone | Found::Unloaded => Err(strings::MAIL_GONE),
    }
}

/// One line of recipients, if there are any.
fn people(label: &'static str, people: &[Mailbox], cx: &Context<Drafts>) -> Option<AnyElement> {
    if people.is_empty() {
        return None;
    }
    let names: Vec<_> = people
        .iter()
        .map(|one| match one.name() {
            "" => one.address().to_owned(),
            name => format!("{name} <{}>", one.address()),
        })
        .collect();
    let muted = theme::current(cx).colors.muted;
    let line = div()
        .flex()
        .gap(px(8.))
        .child(said(label).flex_shrink_0().text_color(muted))
        .child(said(names.join(", ")).flex_1().min_w_0());
    Some(line.into_any_element())
}

fn files(files: &[(String, u64)]) -> Option<AnyElement> {
    if files.is_empty() {
        return None;
    }
    let decimal = strings::DECIMAL_SIGN.get().chars().next().unwrap_or('.');
    let chips = files.iter().enumerate().map(|(index, (name, size))| {
        let id = ("preview-file", index as u64);
        let chip = AttachmentChip::still(id, name.clone(), file_size(*size, decimal));
        div().min_w_0().max_w(px(420.)).child(chip)
    });
    let chips = div().flex().flex_wrap().gap(px(8.)).children(chips);
    Some(chips.into_any_element())
}

fn page(ready: &Ready, cx: &mut Context<Drafts>) -> AnyElement {
    let letter = &ready.letter;
    let subject: SharedString = match letter.subject.trim() {
        "" => strings::NO_SUBJECT.into(),
        subject => subject.to_owned().into(),
    };
    let muted = theme::current(cx).colors.muted;
    let body = if ready.document.blocks.is_empty() {
        said(strings::NO_TEXT.get())
            .text_color(muted)
            .into_any_element()
    } else {
        let view = MailView::new(Rc::clone(&ready.document), Rc::clone(&ready.attached));
        if letter.plain {
            view.plain().into_any_element()
        } else {
            view.into_any_element()
        }
    };
    let open = cx.listener(|this: &mut Drafts, _, _, cx| this.open_picked(cx));
    let open = ActionButton::new(
        "draft-continue",
        strings::CONTINUE_WRITING,
        ButtonKind::Primary,
    )
    .on_click(open);
    let discard = cx.listener(|this: &mut Drafts, _, _, cx| this.discard_picked(cx));
    let discard = ActionButton::new("draft-discard", strings::DISCARD, ButtonKind::Secondary)
        .on_click(discard);
    let content = div()
        .id("draft-preview")
        .test_support()
        .flex()
        .flex_col()
        .gap(px(14.))
        .p(px(20.))
        .child(
            said(subject)
                .text_size(px(19.))
                .line_height(px(26.))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .children(people(strings::TO.get(), &letter.to, cx))
                .children(people(strings::CC, &letter.cc, cx))
                .children(people(strings::BCC, &letter.bcc, cx)),
        )
        .child(div().flex().gap(px(8.)).child(open).child(discard))
        .children(files(&letter.files))
        .child(body);
    Scrolled::column("draft-preview-scroll", div().child(content))
        .flex_1()
        .min_h_0()
        .into_any_element()
}

impl Drafts {
    /// Keeps the preview with the picked draft. One written here is read at once; of one
    /// from the server the content that is there already is kept.
    pub(super) fn look_at_picked(&mut self, cx: &mut Context<Self>) {
        let Some(entry) = self.picked_entry() else {
            self.preview = None;
            return;
        };
        match entry {
            Entry::Here(saved) => {
                let of = entry.pick();
                let state = State::Ready(Box::new(Ready::new(here(saved))));
                self.preview = Some(Preview { of, state });
            }
            Entry::There(listed) => {
                let kept = self.preview.as_ref().is_some_and(|preview| {
                    preview.of == entry.pick() && !matches!(preview.state, State::Failed(_))
                });
                if !kept {
                    let listed = listed.clone();
                    self.load(&listed, cx);
                }
            }
        }
    }

    fn load(&mut self, listed: &ListedDraft, cx: &mut Context<Self>) {
        let (account, key) = (listed.account, listed.key);
        let of = Pick::There(key);
        let state = State::Loading;
        self.preview = Some(Preview { of, state });
        cx.spawn(async move |page, cx| {
            let state = match fetch(&page, account, key, cx).await {
                Ok(letter) => State::Ready(Box::new(Ready::new(letter))),
                Err(reason) => State::Failed(reason),
            };
            // The window is closing if the page is gone.
            let _ = page.update(cx, |this, cx| {
                // Another draft may be picked by now.
                if this
                    .preview
                    .as_ref()
                    .is_some_and(|preview| preview.of == of)
                {
                    this.preview = Some(Preview { of, state });
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The preview, or what stands there instead.
    pub(super) fn beside(&self, cx: &mut Context<Self>) -> AnyElement {
        let none = Vec::<SharedString>::new();
        let content = match self.preview.as_ref().map(|preview| &preview.state) {
            Some(State::Ready(ready)) => {
                let number = match self.picked {
                    Some(Pick::Here(id)) => ("draft-in", id.0.unsigned_abs()),
                    Some(Pick::There(key)) => ("server-draft-in", key.0.unsigned_abs()),
                    None => ("draft-in", 0),
                };
                let frame = div().flex_1().min_h_0().flex().flex_col();
                let draft = Appear::new(number, frame.child(page(ready, cx))).rising(24.);
                draft.into_any_element()
            }
            Some(State::Loading) => {
                let heading = strings::LOADING_MAIL;
                let screen = state_screen("draft-loading", None, heading, none, Vec::new(), cx);
                Late::new("draft-late", screen).into_any_element()
            }
            Some(State::Failed(reason)) => {
                let details = [(*reason).into()];
                let again = cx.listener(|this: &mut Self, _, _, cx| {
                    this.look_at_picked(cx);
                    cx.notify();
                });
                let again =
                    ActionButton::new("draft-again", strings::TRY_AGAIN, ButtonKind::Secondary)
                        .on_click(again);
                let heading = strings::MAIL_FAILED;
                failure_screen("draft-failed", None, heading, details, vec![again], cx)
            }
            None => {
                let heading = strings::PICK_A_DRAFT;
                state_screen("draft-none", None, heading, none, Vec::new(), cx)
            }
        };
        surface(content, cx)
    }
}
