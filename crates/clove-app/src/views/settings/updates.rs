//! The section about newer versions: whether to look at the start, and a search now with its
//! answer.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{SettingsAsk, SettingsPage};
use crate::{
    components::{ActionButton, ButtonKind, SettingRow, Switch, said},
    strings, theme,
    updates::{Step, VERSION},
};

impl SettingsPage {
    pub(super) fn update_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let at_start = !self.settings.no_update_check;
        let toggle = cx.listener(|_, _, _, cx| cx.emit(SettingsAsk::CheckAtStart));
        let switch = Switch::new(
            "settings-update-check",
            strings::CHECK_AT_START,
            at_start,
            toggle,
        );
        let searching = matches!(self.updates.read(cx).step(), Step::Checking);
        let now = ActionButton::new("check-now", strings::CHECK_NOW, ButtonKind::Secondary)
            .small()
            .enabled(!searching)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsAsk::CheckNow)));
        let rows = [
            SettingRow::new("row-update-check", strings::CHECK_AT_START)
                .note(strings::CHECK_AT_START_DETAIL)
                .control(switch)
                .into_any_element(),
            SettingRow::new("row-version", strings::installed_version(VERSION))
                .control(now)
                .into_any_element(),
        ];
        rows.into_iter().chain(self.update_answer(cx)).collect()
    }

    /// What the last search found, if there was one.
    fn update_answer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (text, found): (SharedString, bool) = match self.updates.read(cx).step() {
            Step::Idle => return None,
            Step::Checking => (strings::UPDATE_CHECKING.into(), false),
            Step::Current => (strings::up_to_date(VERSION).into(), false),
            Step::CheckFailed => (strings::UPDATE_CHECK_FAILED.into(), false),
            Step::Found(release) => {
                let newer = release.version.to_string();
                (strings::newer_version(&newer, VERSION).into(), true)
            }
            Step::Loading(..) => (strings::UPDATE_LOADING.into(), true),
            Step::LoadFailed(_, problem) => (problem.text().into(), true),
            Step::Ready(..) => (strings::VERIFYING.into(), false),
        };
        let muted = theme::current(cx).colors.muted;
        let show = found.then(|| {
            ActionButton::new("show-update", strings::SHOW_UPDATE, ButtonKind::Secondary)
                .small()
                .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsAsk::ShowUpdate)))
        });
        let answer = div()
            .id("update-answer")
            .flex()
            .flex_col()
            .items_start()
            .gap(px(10.))
            .py(px(12.))
            .child(said(text).text_color(muted))
            .children(show)
            .test_support();
        Some(answer.into_any_element())
    }
}
