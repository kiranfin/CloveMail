//! One choice of a list that is searched: a sign, a name and where it belongs.

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Svg, Window, base::Button, div,
    prelude::FluentBuilder as _, px,
};

use super::{shown::shown, spoken::spoken};
use crate::theme;

/// Height of every row.
pub const PICK_ROW: f32 = 32.;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A row of a list of choices. The keys stay in the field above, so the row the keys are on
/// is only marked. Names may come from a server and are cleaned before they are drawn.
#[derive(IntoElement)]
pub struct PickRow {
    id: ElementId,
    icon: Svg,
    label: SharedString,
    place: SharedString,
    chosen: bool,
    on_click: ClickHandler,
}

impl PickRow {
    /// A row that calls `on_click`; `place` says where it belongs.
    pub fn new(
        id: impl Into<ElementId>,
        icon: Svg,
        label: impl Into<SharedString>,
        place: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: shown(label.into()),
            place: shown(place.into()),
            chosen: false,
            on_click: Box::new(on_click),
        }
    }

    /// Marks the row the keys are on.
    #[must_use]
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }
}

impl RenderOnce for PickRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme::current(cx);
        let (c, radius) = (theme.colors.clone(), theme.radii.row);
        let chosen = self.chosen;
        let said = spoken([self.label.as_ref(), self.place.as_ref()]);
        Button::new(self.id)
            .focusable(false)
            .accessibility_label(said)
            .selected(chosen)
            .w_full()
            .h(px(PICK_ROW))
            .flex_shrink_0()
            .justify_start()
            .gap(px(9.))
            .px(px(10.))
            .rounded(px(radius))
            .hover(move |style| style.bg(if chosen { c.selection } else { c.control }))
            .when(chosen, |this| this.bg(c.selection))
            .on_click(self.on_click)
            .child(self.icon)
            .child(div().flex_1().min_w_0().truncate().child(self.label))
            .child(
                div()
                    .max_w(px(170.))
                    .truncate()
                    .text_size(px(12.))
                    .text_color(c.muted)
                    .child(self.place),
            )
    }
}
