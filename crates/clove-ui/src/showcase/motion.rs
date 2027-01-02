//! How things move. One button plays all of it again, since each only moves when it comes.

use crate::{
    components::{
        ActionButton, Appear, ButtonKind, Cascade, Late, NORMAL, arrived, folded, notice, said,
    },
    theme,
};
use gpui_kit::{
    AnyElement, App, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};

use super::{Showcase, block, columns, t};

impl Showcase {
    pub(super) fn motion_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let round = self.round;
        let again = cx.listener(|this: &mut Self, _, _, cx| {
            this.round += 1;
            cx.notify();
        });
        let button = ActionButton::new("replay", t("Noch einmal", "Again"), ButtonKind::Primary)
            .on_click(again);
        let cascade = cascade(round, window, cx);
        columns(
            vec![
                block(t("Abspielen", "Play"), vec![button.into_any_element()], cx),
                block(t("Kaskade", "Cascade"), cascade, cx),
            ],
            vec![
                block(t("Erscheinen", "Appearing"), vec![appearing(round, cx)], cx),
                block(
                    t("Aufklappen", "Unfolding"),
                    vec![unfolding(round, window, cx)],
                    cx,
                ),
                block(t("Spätes Laden", "Late loading"), vec![late(round, cx)], cx),
            ],
        )
    }
}

/// A card to watch moving.
fn card(words: &'static str, cx: &App) -> AnyElement {
    let colors = &theme::current(cx).colors;
    div()
        .p(px(10.))
        .rounded(px(theme::current(cx).radii.row))
        .bg(colors.control)
        .child(said(words))
        .into_any_element()
}

fn cascade(round: u64, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let parts = Cascade::of("cascade", round, window, cx);
    let words = [
        t("Erster Teil", "First part"),
        t("Zweiter Teil", "Second part"),
        t("Dritter Teil", "Third part"),
        t("Vierter Teil", "Fourth part"),
    ];
    let part = |(at, words)| parts.part(at, card(words, cx)).into_any_element();
    words.into_iter().enumerate().map(part).collect()
}

fn appearing(round: u64, cx: &App) -> AnyElement {
    let content = card(t("Steigt an seinen Platz", "Rises into place"), cx);
    Appear::new(("appear", round), div().child(content))
        .rising(12.)
        .into_any_element()
}

fn unfolding(round: u64, window: &mut Window, cx: &mut App) -> AnyElement {
    let progress = arrived(("unfold", round), NORMAL, window, cx);
    let content = card(
        t("Klappt unter seiner Zeile auf", "Unfolds below its line"),
        cx,
    );
    folded(content, progress, 60.).into_any_element()
}

/// Says that it reads only once the reading takes a moment.
fn late(round: u64, cx: &App) -> AnyElement {
    let loading = notice(t("Lädt …", "Loading …"), false, None, cx);
    div()
        .h(px(90.))
        .flex()
        .flex_col()
        .child(Late::new(("late", round), loading))
        .into_any_element()
}
