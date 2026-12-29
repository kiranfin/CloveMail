//! The first page. While there is no address it says what will stand here.

use clove_core::Scene;
use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ObjectFit, ParentElement as _,
    Styled as _, StyledImage as _, base::TestSupportExt as _, div, img, px,
};

use crate::{
    assets::scene_path,
    components::{icon, state_screen},
    strings, theme,
};

/// Height of the picture at the foot of the page.
const SCENE_HEIGHT: f32 = 170.;

/// The start page with the picture `scene` at its foot.
pub(super) fn start_page(scene: Scene, cx: &App) -> AnyElement {
    let theme = theme::current(cx);
    let c = &theme.colors;
    let sign = icon("inbox", c.accent).size(px(40.)).into_any_element();
    let message = state_screen(
        "start-empty",
        Some(sign),
        strings::NO_ADDRESS,
        [strings::NO_ADDRESS_DETAIL.into()],
        Vec::new(),
        cx,
    );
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
