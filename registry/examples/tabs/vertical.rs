//! Vertical
//!
//! `TabsOrientation::Vertical` stacks the tabs in a column, with the panel beside them.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::tabs::{Tabs, TabsOrientation};

#[derive(Default)]
pub struct TabsVertical {
    tab: usize,
}

impl Render for TabsVertical {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .items_start()
            .gap_6()
            .w(px(420.0))
            .child(
                Tabs::new("tabs-vertical", self.tab)
                    .orientation(TabsOrientation::Vertical)
                    .tab("Account")
                    .tab("Password")
                    .tab("Notifications")
                    .on_select(cx.listener(|this, ix: &usize, _, cx| {
                        this.tab = *ix;
                        cx.notify();
                    })),
            )
            .child(div().flex_1().pt_2().text_sm().text_color(theme.muted_foreground).child(
                match self.tab {
                    0 => "Update your name and email address.",
                    1 => "Change your password and sign out other sessions.",
                    _ => "Choose which emails you receive.",
                },
            ))
    }
}
