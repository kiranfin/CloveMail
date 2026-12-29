//! The first page. While there is no address it says so and offers to add one.

use clove_core::{Scene, mail::Account};
use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ObjectFit, ParentElement as _,
    SharedString, Styled as _, StyledImage as _, base::TestSupportExt as _, div, img, px,
};

use super::{AddAddress, sync_status::sync_status};
use crate::{
    accounts::{AccountBook, Broken},
    assets::scene_path,
    components::{ActionButton, ButtonKind, icon, state_screen},
    strings, theme,
};

/// Height of the picture at the foot of the page.
const SCENE_HEIGHT: f32 = 170.;

/// Says that the database cannot be used, and why.
pub(super) fn broken_screen(id: &'static str, broken: Broken, cx: &App) -> AnyElement {
    let detail = match broken {
        Broken::Newer => strings::DATABASE_NEWER,
        Broken::Unreadable => strings::DATABASE_UNREADABLE,
    };
    let accent = theme::current(cx).colors.accent;
    let sign = icon("warn", accent).size(px(40.)).into_any_element();
    let details = [detail.into()];
    let none = Vec::new();
    state_screen(id, Some(sign), strings::NO_DATABASE, details, none, cx)
}

/// What stands above the picture: no database, no address, or addresses without mails.
fn state(book: &AccountBook, cx: &App) -> AnyElement {
    let accent = theme::current(cx).colors.accent;
    let sign = |name| Some(icon(name, accent).size(px(40.)).into_any_element());
    if let Some(broken) = book.broken() {
        return broken_screen("start-broken", broken, cx);
    }
    if !book.accounts().is_empty() {
        let none = Vec::new();
        return state_screen(
            "start-ready",
            sign("inbox"),
            strings::INBOXES,
            inbox_lines(book),
            none,
            cx,
        );
    }
    let add = ActionButton::new("start-add", strings::ADD_ADDRESS, ButtonKind::Primary)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(AddAddress), cx));
    let details = [strings::NO_ADDRESS_DETAIL.into()];
    state_screen(
        "start-empty",
        sign("inbox"),
        strings::NO_ADDRESS,
        details,
        vec![add],
        cx,
    )
}

/// One line for each address about its mail, and what comes of it.
fn inbox_lines(book: &AccountBook) -> Vec<SharedString> {
    let line = |account: &Account| {
        let status = sync_status(book.state(account.id));
        SharedString::from(format!("{}: {status}", account.settings.name))
    };
    book.accounts().iter().map(line).collect()
}

/// The start page with the picture `scene` at its foot.
pub(super) fn start_page(scene: Scene, book: &AccountBook, cx: &App) -> AnyElement {
    let theme = theme::current(cx);
    let c = &theme.colors;
    let message = state(book, cx);
    let path = scene_path(scene, c);
    let picture = path.map(|path| {
        img(path)
            .w_full()
            .h(px(SCENE_HEIGHT))
            .flex_shrink_0()
            .object_fit(ObjectFit::Cover)
    });
    div()
        .id("start-page")
        .test_support()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(theme.radii.panel))
        .bg(c.panel)
        .child(message)
        .children(picture)
        .into_any_element()
}
