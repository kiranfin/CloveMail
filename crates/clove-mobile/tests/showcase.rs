//! The showcase at the size of the phone that was designed for.

use clove_core::{Settings, UiLanguage};
use clove_ui::showcase::Showcase;
use gpui_kit::{AppContext as _, TestAppContext, px, size};

fn columns_at(width: f32, cx: &mut TestAppContext) -> [gpui_kit::Bounds<gpui_kit::Pixels>; 2] {
    cx.update(clove_mobile::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| Showcase::new(Settings::default(), UiLanguage::German, window, cx));
        gpui_kit::base::Root::new(view, window, cx)
    });
    cx.simulate_resize(size(px(width), px(780.)));
    cx.run_until_parked();
    ["column-left", "column-right"].map(|side| cx.debug_bounds(side).unwrap_or_default())
}

#[gpui_kit::test]
fn on_a_phone_the_blocks_stand_below_each_other(cx: &mut TestAppContext) {
    let [left, right] = columns_at(360., cx);

    assert!(left.size.width > px(300.), "{left:?}");
    assert!(
        right.origin.y >= left.origin.y + left.size.height,
        "{right:?}"
    );
}

#[gpui_kit::test]
fn on_a_wide_window_they_stand_side_by_side(cx: &mut TestAppContext) {
    let [left, right] = columns_at(1100., cx);

    assert!(left.size.width > px(300.), "{left:?}");
    assert!(right.origin.x > left.origin.x, "{right:?}");
    assert_eq!(left.origin.y, right.origin.y);
}
