//! Opening the page that changes the look, and doing what it asks for.

use gpui_kit::{AppContext as _, Context, Window};

use super::{Page, Shell};
use crate::views::design::{DesignAsk, DesignPage};

impl Shell {
    /// Shows the page. It remembers the look of this moment, to go back to it.
    pub(super) fn open_design(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Design && !self.composing() {
            return;
        }
        let (look, own) = (self.settings.appearance, self.settings.own_mood);
        let page = cx.new(|_| DesignPage::new(look, own));
        let asked = cx.subscribe(&page, |this, page, ask: &DesignAsk, cx| match *ask {
            DesignAsk::Look(look) => this.set_appearance(look, cx),
            DesignAsk::SaveOwn(look) => {
                this.set_own_mood(look, cx);
                let own = this.settings.own_mood;
                page.update(cx, |page, cx| page.set_own(own, cx));
            }
        });
        self.design = Some((page, asked));
        self.page = Page::Design;
        self.writing.leave();
        cx.notify();
    }
}
