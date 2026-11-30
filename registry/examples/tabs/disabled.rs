//! Disabled
//!
//! Pass indices to `disabled` to dim tabs and ignore clicks on them.
//! @order 3

use gpui::{prelude::*, Context, Window};

use crate::ui::tabs::Tabs;

#[derive(Default)]
pub struct TabsDisabled {
    tab: usize,
}

impl Render for TabsDisabled {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Tabs::new("tabs-disabled", self.tab)
            .tab("Home")
            .tab("Disabled")
            .tab("Settings")
            .disabled([1])
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                this.tab = *ix;
                cx.notify();
            }))
    }
}
