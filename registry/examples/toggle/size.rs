//! Size
//!
//! `ToggleSize::Sm` is 28px tall with smaller text, `Md` (the default) 32px and `Lg` 36px.
//! @order 3

use gpui::{div, prelude::*, Context, Window};

use crate::ui::toggle::{Toggle, ToggleSize, ToggleVariant};

#[derive(Default)]
pub struct ToggleSizes {
    pressed: [bool; 3],
}

impl Render for ToggleSizes {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = [
            (ToggleSize::Sm, "Small"),
            (ToggleSize::Md, "Default"),
            (ToggleSize::Lg, "Large"),
        ];
        div()
            .flex()
            .items_center()
            .gap_2()
            .children(sizes.into_iter().enumerate().map(|(ix, (size, label))| {
                Toggle::new(("toggle-size", ix), self.pressed[ix])
                    .variant(ToggleVariant::Outline)
                    .size(size)
                    .child(label)
                    .on_toggle(cx.listener(move |this, pressed: &bool, _, cx| {
                        this.pressed[ix] = *pressed;
                        cx.notify();
                    }))
            }))
    }
}
