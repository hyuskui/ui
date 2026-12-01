//! Line
//!
//! `TabsVariant::Line` drops the track and marks the active tab with a line under it.
//! @order 1
//! @height 288

use gpui::{prelude::*, Context, Window};

use crate::ui::tabs::{Tabs, TabsVariant};

#[derive(Default)]
pub struct TabsLine {
    tab: usize,
}

impl Render for TabsLine {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Tabs::new("tabs-line", self.tab)
            .variant(TabsVariant::Line)
            .tab("Overview")
            .tab("Analytics")
            .tab("Reports")
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                this.tab = *ix;
                cx.notify();
            }))
    }
}
