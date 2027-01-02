//! The frame around the pages: the side panel below, the page, the dock and the sheet.

use clove_ui::{
    assets::scene_path,
    components::phone::{side_page, undo_toast},
    strings, theme,
};
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Pixels, Render, Rgba, Styled as _, Window, base::TestSupportExt as _, div,
    img, linear_color_stop, linear_gradient, px, relative,
};

use super::Phone;
use crate::nav::Page;

/// The size the landscape is drawn in, wider than any phone.
const SCENE: (f32, f32) = (1200. * 1.6, 170. * 1.6);

/// The landscape behind the head of a page, `down` from its top and as clear as `opacity`
/// says.
pub(super) fn sky(down: f32, opacity: f32, cx: &App) -> Option<AnyElement> {
    let theme = theme::current(cx);
    let path = scene_path(theme.appearance.scene, &theme.colors)?;
    let drawing = img(path).w(px(SCENE.0)).h(px(SCENE.1)).flex_shrink_0();
    let window = div()
        .absolute()
        .left_0()
        .right_0()
        .top(px(down))
        .h(px(SCENE.1))
        .flex()
        .justify_center()
        .overflow_hidden()
        .opacity(opacity)
        .child(drawing);
    Some(window.into_any_element())
}

/// Lets the landscape behind a list run out into the page.
pub(super) fn sky_end(cx: &App) -> AnyElement {
    let panel = theme::current(cx).colors.panel;
    let gone = Rgba { a: 0., ..panel };
    let fade = linear_gradient(
        180.,
        linear_color_stop(gone, 0.),
        linear_color_stop(panel, 0.9),
    );
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(px(100.))
        .h(px(SCENE.1 - 100.))
        .bg(fade)
        .into_any_element()
}

/// The room the system needs at the edges, and the keyboard at the lower one.
#[derive(Debug, Clone, Copy)]
pub(super) struct Room {
    pub top: Pixels,
    pub low: Pixels,
}

impl Phone {
    fn room(&self, window: &Window) -> Room {
        let insets = window.insets();
        let (top, low) = self.device.bars;
        Room {
            top: insets.safe_area.top.max(top),
            low: insets.safe_area.bottom.max(insets.ime.bottom).max(low),
        }
    }

    fn page(&mut self, room: Room, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let page = match self.nav.page().clone() {
            Page::Start => Self::start_page(room, cx),
            Page::Inbox(_) | Page::Folder(_) => self.list_page(room, cx),
            Page::Reader(id) => self.reader_page(id, room, cx),
            Page::Search => self.search_page(room, window, cx),
        };
        let bar = self.bottom(room, cx);
        let toast = self.note.as_ref().map(|note| {
            let undo = note.undo.is_some().then(|| {
                let run = Self::tap(cx, |this, _, cx| this.undo(cx));
                (strings::UNDO.get().into(), run)
            });
            let above = div().absolute().left_0().right_0().px(px(14.));
            above
                .bottom(room.low + px(80.))
                .child(undo_toast(note.words.clone(), undo, cx))
        });
        div()
            .relative()
            .size_full()
            .bg(theme::current(cx).colors.panel)
            .child(page)
            .children(bar)
            .children(toast)
            .into_any_element()
    }
}

impl Render for Phone {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(px(16. * self.device.text_scale));
        let room = self.room(window);
        let page = self.page(room, window, cx);
        let side = self.side_panel(room, cx);
        let close = Self::go(cx, |nav| nav.side = false);
        let framed = side_page(self.nav.side, side, page, close, window, cx);
        let sheet = self.open_sheet(room, cx);
        let colors = &theme::current(cx).colors;
        div()
            .id("phone")
            .test_support()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                // Android sends its back gesture and button as Escape.
                if event.keystroke.key == "escape" && this.back(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .relative()
            .size_full()
            .bg(colors.bg)
            .text_color(colors.text)
            .line_height(relative(1.35))
            .font_family(theme::current(cx).appearance.typeface.interface_family())
            .child(framed)
            .children(sheet)
    }
}
