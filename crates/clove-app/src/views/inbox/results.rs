//! How the results of a search look: what a row says more, what stands in place of the list
//! and the way to the servers below.

use std::rc::Rc;

use clove_core::{mail::MessageKey, search::Field};
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{
    Inbox, Load,
    place::folder_title,
    reading::FOUND_SHOWN,
    search::{Search, ServerSearch},
};
use crate::{
    components::{ActionButton, ButtonKind, Finding, MailRow, said, state_screen},
    strings, theme,
    views::start_page::broken_screen,
};

fn quiet(
    id: &'static str,
    heading: strings::Text,
    detail: Option<strings::Text>,
    cx: &App,
) -> AnyElement {
    let details = detail.map(SharedString::from);
    state_screen(id, None, heading, details, Vec::new(), cx)
}

impl Inbox {
    /// The words of a search marked in a row, and the folder the mail lies in.
    pub(super) fn found_row(&self, row: MailRow, key: MessageKey) -> MailRow {
        let Some(search) = &self.search else {
            return row;
        };
        let finding = |field| Finding {
            words: Rc::from(search.query.marked_in(field)),
            ..Finding::default()
        };
        let files = search.hits.get(&key).is_some_and(|hit| hit.has_attachments);
        row.found(finding(Field::Sender), finding(Field::Subject))
            .files(files, strings::HAS_FILES)
    }

    /// What the folder of a found mail is called.
    pub(super) fn found_in(&self, key: MessageKey) -> Option<SharedString> {
        let hit = self.search.as_ref()?.hits.get(&key)?;
        let folders = self.folders.values().flatten();
        let mut folders = folders.filter(|folder| folder.id == hit.folder);
        folders.next().map(folder_title)
    }

    /// What stands instead of the results, `None` if there are some.
    fn no_results(&self, search: &Search, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(broken) = self.broken {
            return Some(broken_screen("inbox-broken", broken, cx));
        }
        if self.accounts.is_empty() {
            return Some(super::states::no_address(cx));
        }
        if matches!(self.load, Load::Failed) {
            let again = cx.listener(|this: &mut Self, _, _, cx| {
                this.load = Load::Waiting;
                this.restart(cx);
                cx.notify();
            });
            let again =
                ActionButton::new("search-again", strings::TRY_AGAIN, ButtonKind::Secondary)
                    .on_click(again);
            let heading = strings::SEARCH_FAILED;
            return Some(state_screen(
                "search-failed",
                None,
                heading,
                Vec::new(),
                vec![again],
                cx,
            ));
        }
        if search.query.is_empty() {
            let (heading, detail) = (strings::SEARCH_HINT, strings::SEARCH_HINT_DETAIL);
            return Some(quiet("search-hint", heading, Some(detail), cx));
        }
        if !self.listed.is_empty() {
            return None;
        }
        Some(match search.total {
            None => quiet("search-running", strings::SEARCHING, None, cx),
            Some(_) => quiet("search-none", strings::NOTHING_FOUND, None, cx),
        })
    }

    /// Why a mail may be missing, and the way to the servers. Only words are asked there.
    fn server_block(search: &Search, cx: &mut Context<Self>) -> Option<AnyElement> {
        if search.query.terms.is_empty() {
            return None;
        }
        let c = theme::current(cx).colors.clone();
        let text = match search.server {
            ServerSearch::NotAsked => strings::OLDER_NOT_HERE,
            ServerSearch::Running => strings::SEARCHING_SERVER,
            ServerSearch::Done => strings::SERVER_SEARCHED,
            ServerSearch::Failed => strings::SERVER_FAILED,
        };
        let ask = matches!(search.server, ServerSearch::NotAsked | ServerSearch::Failed);
        let button = ask.then(|| {
            let ask = cx.listener(|this: &mut Self, _, _, cx| this.search_servers(cx));
            let label = strings::SEARCH_SERVER;
            let button = ActionButton::new("search-server", label, ButtonKind::Secondary)
                .small()
                .on_click(ask);
            div().flex().child(button)
        });
        let failed = search.server == ServerSearch::Failed;
        let block = div()
            .id("search-server-line")
            .test_support()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(8.))
            .border_t_1()
            .border_color(c.line)
            .text_size(px(12.))
            .text_color(if failed { c.bad } else { c.muted })
            .child(said(text))
            .children(button);
        Some(block.into_any_element())
    }

    /// The body of the panel while a search is open.
    pub(super) fn results(&self, search: &Search, cx: &mut Context<Self>) -> AnyElement {
        let chips = Self::chips(search, cx);
        let list = match self.no_results(search, cx) {
            Some(state) => div().flex().flex_col().child(state).into_any_element(),
            None => self.mails(cx),
        };
        let server = Self::server_block(search, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(chips)
            .child(div().flex_1().min_h_0().flex().flex_col().child(list))
            .children(server)
            .into_any_element()
    }

    /// The number of results, and whether not all of them are listed.
    pub(super) fn result_texts(search: &Search) -> (SharedString, String) {
        let title = match search.total {
            None => strings::SEARCH_TITLE.into(),
            Some(1) => strings::ONE_HIT.into(),
            Some(count) => format!("{count} {}", strings::HITS).into(),
        };
        let cut = search.total.is_some_and(|total| total > FOUND_SHOWN);
        let foot = if cut {
            format!("{} {FOUND_SHOWN}", strings::NEWEST_SHOWN.get())
        } else {
            String::new()
        };
        (title, foot)
    }
}
