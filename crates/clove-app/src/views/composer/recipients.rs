//! One recipient line of the composer: what is settled, what is typed and who is offered.
//! Everything works with the keyboard: arrows and Enter or Tab take somebody over, Escape
//! closes the list, Backspace takes the last one away and Shift+Delete forgets a suggestion.

use std::path::PathBuf;

use clove_core::{
    compose::{Contact, all_usable, split_recipients, suggest, typed_recipients},
    mail::Mailbox,
};
use clove_store::MailStore;
use gpui_kit::{
    Context, Entity, EventEmitter, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Subscription, Window,
    component::input::{Backspace, Enter, Escape, IndentInline, MoveDown, MoveUp},
    div,
};

use crate::{
    components::{FieldEvent, FieldState, RecipientChip, RecipientField, Suggestion, field_state},
    strings::Text,
    views::shell::ForgetSuggestion,
};

/// How many are offered at once.
const OFFERED: usize = 6;

/// What the recipients are has changed.
pub(super) struct RecipientsChanged;

impl EventEmitter<RecipientsChanged> for Recipients {}

pub(super) struct Recipients {
    id: &'static str,
    label: Text,
    database: PathBuf,
    chips: Vec<Mailbox>,
    input: Entity<FieldState>,
    /// Read again when the keyboard comes, so that they are current.
    contacts: Vec<Contact>,
    highlighted: usize,
    /// The list was closed with Escape until something else is typed.
    closed: bool,
    _typing: Subscription,
}

impl Recipients {
    pub(super) fn new(
        id: &'static str,
        label: Text,
        database: PathBuf,
        chips: Vec<Mailbox>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = field_state("", false, window, cx);
        let typing = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            this.on_typed(event, window, cx);
        });
        let mut this = Self {
            id,
            label,
            database,
            chips,
            input,
            contacts: Vec::new(),
            highlighted: 0,
            closed: false,
            _typing: typing,
        };
        this.read_contacts();
        this
    }

    /// Everyone named, what is still being typed included.
    pub(super) fn value(&self, cx: &gpui_kit::App) -> Vec<Mailbox> {
        let mut all = self.chips.clone();
        all.extend(typed_recipients(&self.input.read(cx).value()));
        all
    }

    pub(super) fn is_empty(&self, cx: &gpui_kit::App) -> bool {
        self.value(cx).is_empty()
    }

    pub(super) fn take_keys(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.read(cx).focus_handle(cx).focus(window, cx);
    }

    fn typed(&self, cx: &Context<Self>) -> String {
        self.input.read(cx).value().to_string()
    }

    fn put(&self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = text.to_owned();
        self.input
            .update(cx, |input, cx| input.set_value(text, window, cx));
    }

    fn settle(&mut self, new: impl IntoIterator<Item = Mailbox>) {
        for one in new {
            let twice = self
                .chips
                .iter()
                .any(|chip| chip.address().eq_ignore_ascii_case(one.address()));
            if !twice {
                self.chips.push(one);
            }
        }
    }

    /// Makes chips of everything in the field.
    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.typed(cx);
        if typed.trim().is_empty() {
            return;
        }
        self.settle(typed_recipients(&typed));
        self.put("", window, cx);
    }

    /// Makes chips of what a comma or a line end has finished.
    fn commit_finished(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The mark stands for what is not finished yet.
        let marked = format!("{}\u{1}", self.typed(cx));
        let mut parts = split_recipients(&marked);
        let rest = parts.pop().unwrap_or_default().trim_end_matches('\u{1}');
        if parts.is_empty() {
            return;
        }
        self.settle(typed_recipients(&parts.join("\n")));
        self.put(rest, window, cx);
    }

    fn on_typed(&mut self, event: &FieldEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            FieldEvent::Change => {
                (self.closed, self.highlighted) = (false, 0);
                self.commit_finished(window, cx);
                cx.emit(RecipientsChanged);
            }
            FieldEvent::Focus => self.read_contacts(),
            FieldEvent::Blur => {
                self.commit(window, cx);
                cx.emit(RecipientsChanged);
            }
            FieldEvent::PressEnter { .. } => {}
        }
        cx.notify();
    }

    fn read_contacts(&mut self) {
        let read = MailStore::open(&self.database).and_then(|store| store.contacts());
        self.contacts = read
            .inspect_err(|error| tracing::warn!(%error, "nobody can be suggested"))
            .unwrap_or_default();
    }

    /// Who is offered right now.
    fn offered(&self, window: &Window, cx: &Context<Self>) -> Vec<Contact> {
        let focused = self.input.read(cx).focus_handle(cx).is_focused(window);
        if !focused || self.closed {
            return Vec::new();
        }
        let taken: Vec<&str> = self.chips.iter().map(Mailbox::address).collect();
        let found = suggest(&self.contacts, &self.typed(cx), &taken, OFFERED);
        found.into_iter().cloned().collect()
    }

    fn pick(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(one) = self.offered(window, cx).into_iter().nth(index) else {
            return;
        };
        self.settle([Mailbox::new(&one.name, &one.address)]);
        self.put("", window, cx);
        self.highlighted = 0;
        cx.emit(RecipientsChanged);
        cx.notify();
    }

    fn forget(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(one) = self.offered(window, cx).into_iter().nth(index) else {
            return;
        };
        let forgotten =
            MailStore::open(&self.database).and_then(|mut s| s.forget_contact(&one.address));
        match forgotten {
            Ok(()) => self.read_contacts(),
            Err(error) => tracing::warn!(%error, "a suggestion stays"),
        }
        self.highlighted = 0;
        cx.notify();
    }

    fn remove(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.chips.len() {
            self.chips.remove(index);
            cx.emit(RecipientsChanged);
            cx.notify();
        }
    }

    /// Moves the mark in the list, around its ends.
    fn step(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let count = self.offered(window, cx).len();
        if count == 0 {
            return;
        }
        cx.stop_propagation();
        let step = if back { count - 1 } else { 1 };
        self.highlighted = (self.highlighted + step) % count;
        cx.notify();
    }

    fn on_enter(&mut self, enter: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        // Ctrl+Enter is not for this line.
        if enter.secondary {
            return;
        }
        if !self.offered(window, cx).is_empty() {
            cx.stop_propagation();
            self.pick(self.highlighted, window, cx);
        } else if !self.typed(cx).trim().is_empty() {
            cx.stop_propagation();
            self.commit(window, cx);
            cx.emit(RecipientsChanged);
            cx.notify();
        }
    }

    fn on_tab(&mut self, _: &IndentInline, window: &mut Window, cx: &mut Context<Self>) {
        if !self.offered(window, cx).is_empty() {
            cx.stop_propagation();
            self.pick(self.highlighted, window, cx);
        }
    }

    fn on_escape(&mut self, _: &Escape, window: &mut Window, cx: &mut Context<Self>) {
        if !self.offered(window, cx).is_empty() {
            cx.stop_propagation();
            self.closed = true;
            cx.notify();
        }
    }

    /// In an empty field the last one goes; one that is no address comes back to be fixed.
    fn on_backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        // A space after the last comma does not count.
        if !self.typed(cx).trim().is_empty() {
            return;
        }
        let Some(last) = self.chips.pop() else {
            return;
        };
        cx.stop_propagation();
        if !all_usable(std::slice::from_ref(&last)) {
            self.put(last.address(), window, cx);
        }
        cx.emit(RecipientsChanged);
        cx.notify();
    }

    fn on_forget(&mut self, _: &ForgetSuggestion, window: &mut Window, cx: &mut Context<Self>) {
        if !self.offered(window, cx).is_empty() {
            cx.stop_propagation();
            self.forget(self.highlighted, window, cx);
        }
    }

    fn field(&self, window: &Window, cx: &mut Context<Self>) -> RecipientField {
        let chips = self.chips.iter().map(|one| RecipientChip {
            label: one.shown_as().to_owned().into(),
            address: one.address().to_owned().into(),
            wrong: !all_usable(std::slice::from_ref(one)),
        });
        let offered = self.offered(window, cx).into_iter();
        let offered = offered.map(|one| Suggestion {
            name: one.name.into(),
            address: one.address.into(),
        });
        let this = cx.entity().downgrade();
        let (remove, pick, forget) = (this.clone(), this.clone(), this);
        RecipientField::new(self.id, self.label.get(), &self.input)
            .chips(chips.collect(), move |index, _, cx| {
                // The window is closing if the line is gone.
                let _ = remove.update(cx, |this, cx| this.remove(index, cx));
            })
            .suggestions(
                offered.collect(),
                self.highlighted,
                move |index, window, cx| {
                    let _ = pick.update(cx, |this, cx| this.pick(index, window, cx));
                },
                move |index, window, cx| {
                    let _ = forget.update(cx, |this, cx| this.forget(index, window, cx));
                },
            )
    }
}

impl Render for Recipients {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .key_context("Recipients")
            .capture_action(cx.listener(|this, _: &MoveUp, window, cx| {
                this.step(true, window, cx);
            }))
            .capture_action(cx.listener(|this, _: &MoveDown, window, cx| {
                this.step(false, window, cx);
            }))
            .capture_action(cx.listener(Self::on_enter))
            .capture_action(cx.listener(Self::on_tab))
            .capture_action(cx.listener(Self::on_escape))
            .capture_action(cx.listener(Self::on_backspace))
            .capture_action(cx.listener(Self::on_forget))
            .child(self.field(window, cx))
    }
}
