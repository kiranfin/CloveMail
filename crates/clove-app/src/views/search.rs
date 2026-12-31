//! The field of the search and the filters beside it. What is typed to the end as a filter
//! leaves the field and stands below as a chip. Nothing of it is saved or logged.

use clove_core::search::{Chip, SearchQuery};
use gpui_kit::{
    Context, Entity, EventEmitter, Focusable as _, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Render, Styled as _, Subscription, Window, div,
};

use crate::{
    components::{FieldEvent, FieldState, SearchField, field_state},
    strings,
};

/// What the field asks of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SearchAsked {
    /// Something else is searched for.
    Changed,
    /// The search shall end.
    Close,
    /// The next or the previous result, by an arrow key.
    Step { down: bool },
    /// The keyboard goes to the results.
    Enter,
}

impl EventEmitter<SearchAsked> for SearchBar {}

/// The field and the filters.
pub(crate) struct SearchBar {
    field: Entity<FieldState>,
    chips: Vec<Chip>,
    /// What was last said to be searched.
    said: SearchQuery,
    _typed: Subscription,
}

/// Puts `chip` among `chips`. Only words of a sender, recipient or subject add up.
fn put(chips: &mut Vec<Chip>, chip: Chip) {
    let replaces = |old: &Chip| {
        matches!(
            (old, &chip),
            (Chip::Folder(_), Chip::Folder(_))
                | (Chip::After(_), Chip::After(_))
                | (Chip::Before(_), Chip::Before(_))
        ) || *old == chip
    };
    chips.retain(|old| !replaces(old));
    chips.push(chip);
}

impl SearchBar {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field: Entity<FieldState> = field_state(strings::SEARCH, false, window, cx);
        let typed = cx.subscribe_in(&field, window, |this, _, event, window, cx| {
            if matches!(event, FieldEvent::Change) {
                this.typed(window, cx);
            }
        });
        Self {
            field,
            chips: Vec::new(),
            said: SearchQuery::default(),
            _typed: typed,
        }
    }

    /// What is searched for now.
    pub(crate) fn query(&self, cx: &gpui_kit::App) -> SearchQuery {
        SearchQuery::with_chips(&self.field.read(cx).value(), &self.chips)
    }

    pub(crate) fn chips(&self) -> &[Chip] {
        &self.chips
    }

    /// Puts the keyboard into the field.
    pub(crate) fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.field.focus_handle(cx).focus(window, cx);
    }

    /// Switches a filter on.
    pub(crate) fn add(&mut self, chip: Chip, cx: &mut Context<Self>) {
        put(&mut self.chips, chip);
        self.changed(cx);
    }

    /// Takes the filter at `at` off.
    pub(crate) fn remove(&mut self, at: usize, cx: &mut Context<Self>) {
        if at < self.chips.len() {
            self.chips.remove(at);
            self.changed(cx);
        }
    }

    /// Writes the beginning of a filter behind what is typed, for the user to finish.
    pub(crate) fn begin(&mut self, filter: &str, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.field.read(cx).value();
        let typed = match typed.trim_end() {
            "" => filter.to_owned(),
            words => format!("{words} {filter}"),
        };
        self.field
            .update(cx, |field, cx| field.set_value(typed, window, cx));
        self.focus(window, cx);
        self.changed(cx);
    }

    fn typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (chips, rest) = SearchQuery::take_chips(&self.field.read(cx).value());
        if !chips.is_empty() {
            for chip in chips {
                put(&mut self.chips, chip);
            }
            self.field
                .update(cx, |field, cx| field.set_value(rest, window, cx));
        }
        self.changed(cx);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let query = self.query(cx);
        if query != self.said {
            self.said = query;
            cx.emit(SearchAsked::Changed);
        }
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => cx.emit(SearchAsked::Close),
            "up" => cx.emit(SearchAsked::Step { down: false }),
            "down" => cx.emit(SearchAsked::Step { down: true }),
            "enter" => cx.emit(SearchAsked::Enter),
            // Behind the last chip, it takes that one off.
            "backspace" if self.field.read(cx).value().is_empty() && !self.chips.is_empty() => {
                self.remove(self.chips.len() - 1, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for SearchBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = cx.entity().downgrade();
        let close = move |_: &mut Window, cx: &mut gpui_kit::App| {
            // The window is closing if the bar is gone.
            let _ = bar.update(cx, |_, cx| cx.emit(SearchAsked::Close));
        };
        let field = SearchField::new(&self.field, strings::SEARCH, strings::END_SEARCH, close);
        div()
            .w_full()
            .capture_key_down(cx.listener(|this: &mut Self, event, _, cx| this.on_key(event, cx)))
            .child(field)
    }
}
