//! What can be dragged onto an entry of the side panel, and dragging the entry itself to
//! another place in its list.

use std::any::Any;

use gpui_kit::{
    App, AppContext as _, InteractiveElement, Rgba, SharedString, StatefulInteractiveElement,
    Styled as _, Window, base::Button, px,
};

use super::DragChip;

/// An entry that is being dragged.
struct EntryDrag {
    place: Place,
}

/// Where an entry stands, if it can be dragged to another place.
#[derive(Clone, Copy)]
pub(super) struct Place {
    /// Which list it is in; only entries of one list change places.
    pub list: u64,
    /// Where it stands there.
    pub at: usize,
    /// What the owner of the list knows it by.
    pub key: u64,
}

type Accepts = Box<dyn Fn(&dyn Any) -> bool>;
type Wire = Box<dyn FnOnce(Button, Rgba) -> Button>;

/// One kind of thing an entry takes. An entry can take several.
pub(super) struct Landing {
    accepts: Accepts,
    wire: Wire,
}

impl Landing {
    /// Takes a dragged `T` that `accepts` says yes to, and rings the entry while it is over.
    pub(super) fn ringed<T: 'static>(
        accepts: impl Fn(&T) -> bool + 'static,
        on_drop: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            accepts: Box::new(move |value| value.downcast_ref::<T>().is_some_and(&accepts)),
            wire: Box::new(move |entry, accent| {
                entry
                    .drag_over::<T>(move |style, _, _, _| style.border_color(accent))
                    .on_drop(on_drop)
            }),
        }
    }

    /// Takes another entry of the list of `here`, which then stands where this one was.
    pub(super) fn reordering(
        here: Place,
        on_move: impl Fn(u64, &mut Window, &mut App) + 'static,
    ) -> Self {
        let other = neighbor_of(here);
        Self {
            accepts: Box::new(other),
            wire: Box::new(move |entry, accent| reordered(entry, here, accent, on_move)),
        }
    }
}

/// `entry`, which stands at `here`, takes another one of its list let go on it. What it
/// accepts is up to its `can_drop`.
pub(super) fn reordered<E: InteractiveElement>(
    entry: E,
    here: Place,
    accent: Rgba,
    on_move: impl Fn(u64, &mut Window, &mut App) + 'static,
) -> E {
    entry
        // A line on the side the dragged entry will come to stand on.
        .drag_over::<EntryDrag>(move |style, drag, _, _| {
            let style = style.border_color(accent);
            if drag.place.at < here.at {
                style.border_b(px(2.))
            } else {
                style.border_t(px(2.))
            }
        })
        .on_drop(move |drag: &EntryDrag, window, cx| on_move(drag.place.key, window, cx))
}

/// Whether what is dragged is another entry of the list of `here`.
pub(super) fn neighbor_of(here: Place) -> impl Fn(&dyn Any) -> bool + 'static {
    move |value| {
        let drag = value.downcast_ref::<EntryDrag>();
        drag.is_some_and(|drag| drag.place.list == here.list && drag.place.at != here.at)
    }
}

/// `entry` picks itself up from `place`.
pub(super) fn carried<E: StatefulInteractiveElement>(
    entry: E,
    place: Place,
    label: SharedString,
) -> E {
    entry.on_drag(EntryDrag { place }, move |_, grab, _, cx| {
        let chip = DragChip::new(label.clone(), grab);
        cx.new(|_| chip)
    })
}

/// `entry` takes what the landings say.
pub(super) fn landing(entry: Button, landings: Vec<Landing>, accent: Rgba) -> Button {
    if landings.is_empty() {
        return entry;
    }
    let (accepts, wires): (Vec<Accepts>, Vec<Wire>) = landings
        .into_iter()
        .map(|one| (one.accepts, one.wire))
        .unzip();
    let entry = entry.can_drop(move |value, _, _| accepts.iter().any(|accepts| accepts(value)));
    wires
        .into_iter()
        .fold(entry, |entry, wire| wire(entry, accent))
}
