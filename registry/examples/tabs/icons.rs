//! Icons
//!
//! `tab_with_icon` puts a 16px icon before the label, tinted like it.
//! @order 4
//! @height 288

use gpui::{prelude::*, Context, Window};

use crate::icons::{APP_WINDOW, CODE};
use crate::ui::tabs::Tabs;

#[derive(Default)]
pub struct TabsIcons {
    tab: usize,
}

impl Render for TabsIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Tabs::new("tabs-icons", self.tab)
            .tab_with_icon(APP_WINDOW, "Preview")
            .tab_with_icon(CODE, "Code")
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                this.tab = *ix;
                cx.notify();
            }))
    }
}
