//! The line below the title bar: what can be done with the picked mail, and the button that
//! changes the look.

use clove_core::mail::Action;
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, div, px,
};

use super::{
    Page, Shell,
    menus::{Which, on_shell},
};
use crate::{components::ToolButton, strings};

impl Shell {
    fn mail_tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.page != Page::Inbox {
            return Vec::new();
        }
        let picked = self.inbox.read(cx).picked();
        let why = picked.is_none().then(|| strings::PICK_FIRST.into());
        let act = |id, glyph, label: strings::Text, action| {
            let inbox = self.inbox.clone();
            ToolButton::new(id, glyph, label, move |_, window, cx| {
                inbox.update(cx, |inbox, cx| {
                    inbox.act(action, cx);
                    inbox.take_keys(window, cx);
                });
            })
            .enabled(picked.is_some())
            .why(why.clone())
        };
        let archive = act("tool-archive", "archive", strings::ARCHIVE, Action::Archive)
            .keys(Some(strings::ARCHIVE_KEY.into()));
        let delete = act("tool-delete", "trash", strings::DELETE, Action::Trash)
            .keys(Some(strings::DELETE_KEY.into()))
            .icon_only(true);
        let seen = picked.is_some_and(|(_, seen)| seen);
        let mark = if picked.is_none() || seen {
            strings::MARK_UNREAD
        } else {
            strings::MARK_READ
        };
        let mark = act("tool-seen", "mail", mark, Action::SetSeen(!seen))
            .keys(Some(strings::SEEN_KEY.into()));
        vec![
            archive.into_any_element(),
            delete.into_any_element(),
            mark.into_any_element(),
        ]
    }

    pub(super) fn toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let shell = cx.entity().downgrade();
        let press = on_shell(&shell, |this, _, _| {
            this.opened.pressed = this.opened.which().filter(|&open| open == Which::Design);
        });
        let click = on_shell(&shell, |this, window, cx| {
            this.click_menu(Which::Design, window, cx);
        });
        let button = ToolButton::new("design", "look", strings::DESIGN, move |_, window, cx| {
            click(window, cx);
        })
        .switched_on(self.opened.which() == Some(Which::Design));
        let menu = self
            .opened
            .element(Which::Design)
            .map(|menu| div().absolute().right_0().top(px(32.)).child(menu));
        div()
            .h(px(40.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .px(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .children(self.mail_tools(cx)),
            )
            .child(
                div()
                    .relative()
                    .capture_any_mouse_down(move |_, window, cx| press(window, cx))
                    .child(button)
                    .children(menu),
            )
            .into_any_element()
    }
}
