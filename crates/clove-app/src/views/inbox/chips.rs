//! The filters above the results: those that are set, those that can be, and the choices
//! behind a time or a folder.

use clove_core::search::{Chip, Day};
use gpui_kit::{
    ClickEvent, Context, Div, ParentElement as _, Pixels, Point, SharedString, Styled as _, Window,
    div, px,
};
use jiff::{ToSpan as _, ZonedDateTime, civil::Date};

use super::{Inbox, place::folder_title, search::Search};
use crate::{
    components::{FilterChip, MenuItem, MenuLine, OpenMenu},
    strings,
};

/// The name of a chip that is switched on.
fn chip_label(chip: &Chip) -> String {
    let with = |name: strings::Text, value: &str| format!("{}: {value}", name.get());
    match chip {
        Chip::Sender(text) => with(strings::CHIP_FROM, text),
        Chip::Recipients(text) => with(strings::CHIP_TO, text),
        Chip::Subject(text) => with(strings::CHIP_SUBJECT, text),
        Chip::Attachment => strings::CHIP_ATTACHMENT.get().to_owned(),
        Chip::Unread => strings::CHIP_UNREAD.get().to_owned(),
        Chip::Folder(name) => with(strings::CHIP_FOLDER, name),
        Chip::After(day) => format!("{} {day}", strings::CHIP_AFTER.get()),
        Chip::Before(day) => format!("{} {day}", strings::CHIP_BEFORE.get()),
    }
}

/// The times that can be picked, each with the filters for it.
fn times(today: Date) -> Vec<(strings::Text, Vec<Chip>)> {
    let day = |date: Date| Day::parse(&date.to_string());
    let after = |date: Date| day(date).map(Chip::After);
    let before = |date: Date| day(date).map(Chip::Before);
    let january = |year: i16| Date::new(year, 1, 1).ok();
    let this = january(today.year());
    let last = january(today.year() - 1);
    let all = |chips: [Option<Chip>; 2]| chips.into_iter().flatten().collect::<Vec<_>>();
    vec![
        (
            strings::LAST_WEEK,
            all([after(today.saturating_sub(7.days())), None]),
        ),
        (
            strings::LAST_MONTH,
            all([after(today.saturating_sub(30.days())), None]),
        ),
        (strings::THIS_YEAR, all([this.and_then(after), None])),
        (
            strings::LAST_YEAR,
            all([last.and_then(after), this.and_then(before)]),
        ),
    ]
}

impl Inbox {
    /// Adds these filters to the search.
    fn add_chips(&mut self, chips: &[Chip], cx: &mut Context<Self>) {
        if let Some(bar) = self.search_bar() {
            bar.update(cx, |bar, cx| {
                for chip in chips {
                    bar.add(chip.clone(), cx);
                }
            });
        }
    }

    /// A menu whose entries add filters.
    fn open_choice(
        &mut self,
        choices: Vec<(SharedString, Vec<Chip>)>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let inbox = cx.entity().downgrade();
        let lines = choices.into_iter().map(|(label, chips)| {
            let inbox = inbox.clone();
            MenuLine::Item(MenuItem::new(label, move |_, cx| {
                // The window is closing if the inbox is gone.
                let _ = inbox.update(cx, |this, cx| this.add_chips(&chips, cx));
            }))
        });
        let closed = |this: &mut Self, cx: &mut Context<Self>| {
            this.menu = None;
            cx.notify();
        };
        let lines = lines.collect();
        self.menu = Some(OpenMenu::new(lines, Some(position), closed, window, cx));
        cx.notify();
    }

    /// The names of all folders, each once, to search in one of them.
    fn folder_choices(&self) -> Vec<(SharedString, Vec<Chip>)> {
        let mut names: Vec<SharedString> = Vec::new();
        let accounts = self.accounts.iter();
        for folder in accounts.flat_map(|account| self.folders(account.id)) {
            let name = folder_title(folder);
            if folder.selectable && !names.contains(&name) {
                names.push(name);
            }
        }
        let choice = |name: SharedString| (name.clone(), vec![Chip::Folder(name.to_string())]);
        names.into_iter().map(choice).collect()
    }

    /// A chip that switches a filter without a value on.
    fn switch(
        id: &'static str,
        label: strings::Text,
        chip: Chip,
        cx: &mut Context<Self>,
    ) -> FilterChip {
        let on = cx.listener(move |this: &mut Self, _, _, cx| {
            this.add_chips(std::slice::from_ref(&chip), cx);
        });
        FilterChip::new(id, label, on)
    }

    /// A chip that begins a filter the user types the value of.
    fn typed(
        id: &'static str,
        label: strings::Text,
        filter: strings::Text,
        cx: &mut Context<Self>,
    ) -> FilterChip {
        let begin = cx.listener(move |this: &mut Self, _, window, cx| {
            if let Some(bar) = this.search_bar() {
                bar.update(cx, |bar, cx| bar.begin(filter.get(), window, cx));
            }
        });
        FilterChip::new(id, label, begin)
    }

    /// The chips that are switched on, then those that can be.
    pub(super) fn chips(search: &Search, cx: &mut Context<Self>) -> Div {
        let set = search.bar.read(cx).chips().to_vec();
        let mut chips = Self::switched_on(&set, cx);
        chips.extend(Self::offered(&set, cx));
        div()
            .flex_shrink_0()
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .px(px(8.))
            .pb(px(8.))
            .children(chips)
    }

    /// A chip for every filter that is set, which takes it off.
    fn switched_on(set: &[Chip], cx: &mut Context<Self>) -> Vec<FilterChip> {
        let chips = set.iter().enumerate().map(|(at, chip)| {
            let off = cx.listener(move |this: &mut Self, _, _, cx| {
                if let Some(bar) = this.search_bar() {
                    bar.update(cx, |bar, cx| bar.remove(at, cx));
                }
            });
            FilterChip::new(("chip", at), chip_label(chip), off).active(true)
        });
        chips.collect()
    }

    /// The filters that can still be set.
    fn offered(set: &[Chip], cx: &mut Context<Self>) -> Vec<FilterChip> {
        let has = |kind: fn(&Chip) -> bool| set.iter().any(kind);
        let mut chips = Vec::new();
        if !has(|c| *c == Chip::Attachment) {
            let (id, label) = ("add-attachment", strings::CHIP_ATTACHMENT);
            chips.push(Self::switch(id, label, Chip::Attachment, cx));
        }
        if !has(|c| matches!(c, Chip::Sender(_))) {
            let (id, label) = ("add-from", strings::CHIP_FROM);
            chips.push(Self::typed(id, label, strings::TYPED_FROM, cx));
        }
        if !has(|c| matches!(c, Chip::Recipients(_))) {
            let (id, label) = ("add-to", strings::CHIP_TO);
            chips.push(Self::typed(id, label, strings::TYPED_TO, cx));
        }
        if !has(|c| matches!(c, Chip::After(_) | Chip::Before(_))) {
            chips.push(Self::time_chip(cx));
        }
        if !has(|c| matches!(c, Chip::Folder(_))) {
            chips.push(Self::folder_chip(cx));
        }
        if !has(|c| *c == Chip::Unread) {
            let (id, label) = ("add-unread", strings::CHIP_UNREAD);
            chips.push(Self::switch(id, label, Chip::Unread, cx));
        }
        chips
    }

    fn time_chip(cx: &mut Context<Self>) -> FilterChip {
        let choose = cx.listener(|this: &mut Self, event: &ClickEvent, window, cx| {
            let choices = times(ZonedDateTime::now().date()).into_iter();
            let choices = choices.map(|(label, chips)| (label.into(), chips));
            this.open_choice(choices.collect(), event.position(), window, cx);
        });
        FilterChip::new("add-time", strings::CHIP_TIME, choose).menu()
    }

    fn folder_chip(cx: &mut Context<Self>) -> FilterChip {
        let choose = cx.listener(|this: &mut Self, event: &ClickEvent, window, cx| {
            let choices = this.folder_choices();
            this.open_choice(choices, event.position(), window, cx);
        });
        FilterChip::new("add-folder", strings::CHIP_FOLDER, choose).menu()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_year_has_a_first_and_an_end() {
        let today = Date::new(2026, 3, 5).unwrap();
        let chips = times(today);

        let last_year = &chips[3].1;
        let days: Vec<String> = last_year.iter().map(chip_label).collect();

        assert_eq!(days.len(), 2);
        assert!(days[0].ends_with("2025-01-01"));
        assert!(days[1].ends_with("2026-01-01"));
        assert!(chip_label(&chips[0].1[0]).ends_with("2026-02-26"));
    }
}
