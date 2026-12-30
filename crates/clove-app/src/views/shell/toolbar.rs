//! The line below the title bar: what can be done with the picked mail, and the button that
//! changes the look.

use clove_core::{
    compose::Answer,
    mail::{Action, MessageKey},
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, div, px,
};

use super::{
    MoveMails, Page, Shell,
    menus::{Which, on_shell},
};
use crate::{
    components::{ToolButton, search_button, tool_separator},
    strings,
    views::composer::Composer,
};

impl Shell {
    fn mail_tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if let Some(composer) = self.writing.composer() {
            let composer = composer.downgrade();
            let attach =
                ToolButton::new("tool-attach", "clip", strings::ATTACH, move |_, _, cx| {
                    // The window is closing if the composer is gone.
                    let _ = composer.update(cx, |_, cx| Composer::pick_files(cx));
                });
            let shell = cx.entity().downgrade();
            let act = on_shell(&shell, Shell::send_front);
            let send = ToolButton::new("tool-send", "send", strings::SEND, move |_, w, cx| {
                act(w, cx);
            })
            .keys(Some(strings::SEND_KEYS.into()));
            return vec![
                send.into_any_element(),
                attach.into_any_element(),
                Self::discard_tool(cx),
            ];
        }
        if self.page != Page::Inbox {
            return Vec::new();
        }
        self.picked_tools(cx)
    }

    /// Answer, move, archive, delete and mark, for what is picked in the list.
    fn picked_tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let inbox = self.inbox.read(cx);
        let keys = inbox.picked_keys();
        let none = keys.is_empty();
        let seen = !none && inbox.picked_seen();
        // Answering takes one mail, the others as many as are picked.
        let answer_why = inbox.picked().is_none().then(|| strings::PICK_FIRST.into());
        let act = |id, glyph, label, action| self.act_tool(id, glyph, label, action, none, cx);
        let archive = act("tool-archive", "archive", strings::ARCHIVE, Action::Archive)
            .keys(Some(strings::ARCHIVE_KEY.into()));
        let delete = act("tool-delete", "trash", strings::DELETE, Action::Trash)
            .keys(Some(strings::DELETE_KEY.into()))
            .icon_only(true);
        let mark = if none || seen {
            strings::MARK_UNREAD
        } else {
            strings::MARK_READ
        };
        let mark = act("tool-seen", "mail", mark, Action::SetSeen(!seen))
            .keys(Some(strings::SEEN_KEY.into()));
        let mut tools = Self::answer_tools(answer_why.as_ref(), cx);
        tools.push(tool_separator(cx).into_any_element());
        tools.extend([
            self.move_tool(&keys, cx).into_any_element(),
            archive.into_any_element(),
            delete.into_any_element(),
            mark.into_any_element(),
            self.spam_tool(&keys, cx).into_any_element(),
        ]);
        tools
    }

    fn act_tool(
        &self,
        id: &'static str,
        glyph: &'static str,
        label: strings::Text,
        action: Action,
        none: bool,
        cx: &Context<Self>,
    ) -> ToolButton {
        let inbox = self.inbox.clone();
        let barred = self.inbox.read(cx).place().forbids(action);
        let why = barred
            .map(Into::into)
            .or_else(|| none.then(|| strings::PICK_FIRST.into()));
        ToolButton::new(id, glyph, label, move |_, window, cx| {
            inbox.update(cx, |inbox, cx| {
                inbox.act(action, cx);
                inbox.take_keys(window, cx);
            });
        })
        .enabled(!none && barred.is_none())
        .why(why)
    }

    /// "Spam", or "not spam" while what is picked counts as spam already.
    fn spam_tool(&self, keys: &[MessageKey], cx: &Context<Self>) -> ToolButton {
        let none = keys.is_empty();
        let label = if self.inbox.read(cx).counts_as_spam(keys) {
            strings::NOT_SPAM
        } else {
            strings::SPAM
        };
        let inbox = self.inbox.clone();
        ToolButton::new("tool-spam", "spam", label, move |_, window, cx| {
            inbox.update(cx, |inbox, cx| {
                inbox.toggle_spam(cx);
                inbox.take_keys(window, cx);
            });
        })
        .keys(Some(strings::SPAM_KEY.into()))
        .icon_only(true)
        .enabled(!none)
        .why(none.then(|| strings::PICK_FIRST.into()))
    }

    /// Mails move within one address only.
    fn move_tool(&self, keys: &[MessageKey], cx: &mut Context<Self>) -> ToolButton {
        let none = keys.is_empty();
        let one_address = self.inbox.read(cx).account_of(keys).is_some();
        let why = if none {
            Some(strings::PICK_FIRST.into())
        } else {
            (!one_address).then(|| strings::MOVE_ONE_ADDRESS.into())
        };
        let shell = cx.entity().downgrade();
        let choose = on_shell(&shell, |this, window, cx| {
            this.move_picked(&MoveMails, window, cx);
        });
        ToolButton::new("tool-move", "move", strings::MOVE, move |_, w, cx| {
            choose(w, cx);
        })
        .keys(Some(strings::MOVE_KEYS.into()))
        .enabled(one_address)
        .why(why)
    }

    /// Reply, reply to all and forward, grey with `why` while no mail is picked.
    fn answer_tools(why: Option<&SharedString>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let shell = cx.entity().downgrade();
        let tool = |id, glyph, label: strings::Text, keys: strings::Text, kind| {
            let act = on_shell(&shell, move |this, window, cx| {
                this.answer_picked(kind, window, cx);
            });
            ToolButton::new(id, glyph, label, move |_, window, cx| act(window, cx))
                .keys(Some(keys.into()))
                .enabled(why.is_none())
                .why(why.cloned())
        };
        let (reply, keys) = (strings::REPLY, strings::REPLY_KEYS);
        let reply = tool("tool-reply", "reply", reply, keys, Answer::Reply);
        let (all, keys) = (strings::REPLY_ALL, strings::REPLY_ALL_KEYS);
        let all = tool("tool-reply-all", "reply-all", all, keys, Answer::ReplyAll).icon_only(true);
        let (forward, keys) = (strings::FORWARD, strings::FORWARD_KEYS);
        let forward = tool("tool-forward", "forward", forward, keys, Answer::Forward);
        vec![
            reply.into_any_element(),
            all.into_any_element(),
            forward.icon_only(true).into_any_element(),
        ]
    }

    fn discard_tool(cx: &mut Context<Self>) -> AnyElement {
        let shell = cx.entity().downgrade();
        let discard = on_shell(&shell, Shell::discard_front);
        let button = ToolButton::new(
            "tool-discard",
            "trash",
            strings::DISCARD,
            move |_, w, cx| {
                discard(w, cx);
            },
        );
        button.into_any_element()
    }

    fn new_mail_tool(&self, cx: &mut Context<Self>) -> AnyElement {
        let shell = cx.entity().downgrade();
        let new = on_shell(&shell, Shell::new_mail);
        let none = self.book.accounts().is_empty();
        ToolButton::new(
            "new-mail",
            "compose",
            strings::NEW_MAIL,
            move |_, window, cx| new(window, cx),
        )
        .primary()
        .keys(Some(strings::NEW_MAIL_KEYS.into()))
        .enabled(!none)
        .why(none.then(|| strings::ADD_ADDRESS_FIRST.into()))
        .into_any_element()
    }

    /// The field of an open search, else the button that opens it.
    fn search_tool(&self, cx: &mut Context<Self>) -> AnyElement {
        let on_list = self.page == Page::Inbox && !self.composing();
        let bar = self.inbox.read(cx).search_bar().filter(|_| on_list);
        if let Some(bar) = bar {
            return div()
                .w(px(360.))
                .min_w(px(180.))
                .flex_shrink(1.)
                .child(bar)
                .into_any_element();
        }
        let shell = cx.entity().downgrade();
        let open = on_shell(&shell, Shell::open_search);
        let keys = Some(strings::SEARCH_KEYS.into());
        search_button("search", strings::SEARCH, keys, move |_, window, cx| {
            open(window, cx);
        })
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
        let tools = self.mail_tools(cx);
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
                    .child(self.new_mail_tool(cx))
                    // A line only where there is something on its other side.
                    .children((!tools.is_empty()).then(|| tool_separator(cx)))
                    .children(tools),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.))
                    .flex_1()
                    .min_w_0()
                    .child(self.search_tool(cx))
                    .child(
                        div()
                            .relative()
                            .flex_shrink_0()
                            .capture_any_mouse_down(move |_, window, cx| press(window, cx))
                            .child(button)
                            .children(menu),
                    ),
            )
            .into_any_element()
    }
}
