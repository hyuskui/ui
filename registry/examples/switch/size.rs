//! Size
//!
//! `size(SwitchSize::Sm)` draws a smaller track and thumb for dense layouts.
//! @order 5

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::switch::{Switch, SwitchSize};

#[derive(Default)]
pub struct SwitchSizes {
    small: bool,
    default: bool,
}

impl Render for SwitchSizes {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(160.))
            .flex()
            .flex_col()
            .gap(px(20.))
            .child(
                Switch::new("switch-size-sm", self.small)
                    .label("Small")
                    .size(SwitchSize::Sm)
                    .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                        this.small = *on;
                        cx.notify();
                    })),
            )
            .child(
                Switch::new("switch-size-default", self.default)
                    .label("Default")
                    .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                        this.default = *on;
                        cx.notify();
                    })),
            )
    }
}
