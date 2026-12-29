//! Dragging a tab to another place in its strip.

use std::rc::Rc;

use gpui_kit::{
    App, AppContext as _, InteractiveElement, SharedString, StatefulInteractiveElement as _,
    Styled as _, base::Button, px,
};

use super::TabActions;
use crate::{components::DragChip, theme};

/// A tab that is being dragged.
struct TabDrag {
    from: usize,
}

/// `button` picks up the tab at `index`.
pub(super) fn carried(button: Button, index: usize, label: SharedString) -> Button {
    button.on_drag(TabDrag { from: index }, move |_, grab, _, cx| {
        let chip = DragChip::new(label.clone(), grab);
        cx.new(|_| chip)
    })
}

/// The tab at `index` takes another that is let go over it, which then stands where this
/// one was.
pub(super) fn landing<E: InteractiveElement>(
    tab: E,
    index: usize,
    actions: &Rc<TabActions>,
    cx: &App,
) -> E {
    let accent = theme::current(cx).colors.accent;
    let actions = Rc::clone(actions);
    tab.can_drop(move |value, _, _| {
        let drag = value.downcast_ref::<TabDrag>();
        drag.is_some_and(|drag| drag.from != index)
    })
    // A line on the side the dragged tab will come to stand on.
    .drag_over::<TabDrag>(move |style, drag, _, _| {
        let style = style.border_color(accent);
        if drag.from < index {
            style.border_r(px(2.))
        } else {
            style.border_l(px(2.))
        }
    })
    .on_drop(move |drag: &TabDrag, window, cx| {
        (actions.move_to)(drag.from, index, window, cx);
    })
}
