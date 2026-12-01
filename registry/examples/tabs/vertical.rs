//! Vertical
//!
//! `TabsOrientation::Vertical` stacks the tabs in a column.
//! @order 2
//! @height 288

use gpui::{prelude::*, Context, Window};

use crate::ui::tabs::{Tabs, TabsOrientation};

#[derive(Default)]
pub struct TabsVertical {
    tab: usize,
}

impl Render for TabsVertical {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Tabs::new("tabs-vertical", self.tab)
            .orientation(TabsOrientation::Vertical)
            .tab("Account")
            .tab("Password")
            .tab("Notifications")
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                this.tab = *ix;
                cx.notify();
            }))
    }
}
