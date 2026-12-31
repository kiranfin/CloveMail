//! The areas of the window, which F6 goes through: the title line, the toolbar, the side
//! panel, the page and the open mail.

use gpui_kit::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, Window, div,
};

use super::{Page, Shell};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Area {
    Title,
    Tools,
    Panel,
    Page,
    Reader,
}

const AREAS: [Area; 5] = [
    Area::Title,
    Area::Tools,
    Area::Panel,
    Area::Page,
    Area::Reader,
];

/// What holds each area but the reader, which has a keyboard of its own.
pub(super) struct Areas {
    title: FocusHandle,
    tools: FocusHandle,
    panel: FocusHandle,
    page: FocusHandle,
}

impl Areas {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            title: cx.focus_handle(),
            tools: cx.focus_handle(),
            panel: cx.focus_handle(),
            page: cx.focus_handle(),
        }
    }

    /// `content` as the area, without a look of its own.
    pub(super) fn hold(&self, area: Area, content: AnyElement) -> AnyElement {
        let (handle, frame) = match area {
            Area::Title => (&self.title, div().flex_shrink_0()),
            Area::Tools => (&self.tools, div().flex_shrink_0()),
            Area::Panel => (&self.panel, div().flex_shrink_0().min_h_0().flex()),
            Area::Page | Area::Reader => (
                &self.page,
                div().flex_1().min_w_0().min_h_0().flex().flex_col(),
            ),
        };
        frame.track_focus(handle).child(content).into_any_element()
    }
}

impl Shell {
    fn area_now(&self, window: &Window, cx: &App) -> Option<Area> {
        if self.page == Page::Inbox && self.inbox.read(cx).reader_has_keys(window, cx) {
            return Some(Area::Reader);
        }
        let areas = [
            (Area::Title, &self.areas.title),
            (Area::Tools, &self.areas.tools),
            (Area::Panel, &self.areas.panel),
            (Area::Page, &self.areas.page),
        ];
        let holds = |(_, handle): &(Area, &FocusHandle)| handle.contains_focused(window, cx);
        areas.into_iter().find(holds).map(|(area, _)| area)
    }

    /// Puts the keyboard into an area. `false` if there is nothing in it for the keyboard.
    pub(super) fn enter(
        &mut self,
        area: Area,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let handle = match area {
            Area::Title => &self.areas.title,
            Area::Tools => &self.areas.tools,
            Area::Panel => {
                if !self.book.accounts().is_empty() {
                    self.tree.take_keys(window, cx);
                    return true;
                }
                &self.areas.panel
            }
            Area::Page => return self.enter_page(window, cx),
            Area::Reader => {
                let open = self.page == Page::Inbox && !self.composing();
                return open
                    && self
                        .inbox
                        .update(cx, |inbox, cx| inbox.focus_reader(window, cx));
            }
        };
        let handle = handle.clone();
        first_within(&handle, window, cx)
    }

    fn enter_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(front) = self.writing.front {
            self.show_tab(front, window, cx);
            return true;
        }
        match self.page {
            Page::Start if !self.book.accounts().is_empty() => self.focus_start(window, cx),
            Page::Inbox => self
                .inbox
                .update(cx, |inbox, cx| inbox.take_keys(window, cx)),
            Page::Drafts => self
                .drafts
                .update(cx, |drafts, cx| drafts.take_keys(window, cx)),
            Page::Start | Page::Later | Page::Outbox | Page::Design => {
                let handle = self.areas.page.clone();
                return first_within(&handle, window, cx);
            }
        }
        true
    }

    /// F6 and Shift+F6: the next area that has something for the keyboard.
    pub(super) fn step_area(&mut self, step: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.asked() || self.covered() {
            return;
        }
        let count = AREAS.len().cast_signed();
        let now = self.area_now(window, cx);
        let now = now.and_then(|now| AREAS.iter().position(|&area| area == now));
        let start = match now {
            Some(at) => at.cast_signed(),
            None if step > 0 => -1,
            None => count,
        };
        for by in 1..=count {
            let at = (start + step * by).rem_euclid(count).unsigned_abs();
            if self.enter(AREAS[at], window, cx) {
                break;
            }
        }
        cx.notify();
    }
}

/// Gives the keyboard to the first control within `handle`, if there is one.
fn first_within(handle: &FocusHandle, window: &mut Window, cx: &mut App) -> bool {
    let before = window.focused(cx);
    handle.focus(window, cx);
    window.focus_next(cx);
    let found = handle.contains_focused(window, cx) && !handle.is_focused(window);
    if !found && let Some(before) = before {
        before.focus(window, cx);
    }
    found
}
