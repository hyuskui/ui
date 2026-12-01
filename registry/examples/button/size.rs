//! Size
//!
//! `ButtonSize::Xs`, `Sm`, `Md` (the default) and `Lg`: 24, 28, 32 and 36px tall. Add
//! `icon_only()` for a square button of the same height.
//! @order 1

use gpui::{div, prelude::*, px, svg, App, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::icons::ARROW_UP_RIGHT;

pub fn button_size(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    let row = |label: &'static str, size: ButtonSize| {
        // Icons are 12px at xs and 16px otherwise, as in nova's `size-3` for `icon-xs`.
        let icon_size = if size == ButtonSize::Xs { 12.0 } else { 16.0 };
        div()
            .flex()
            .items_start()
            .gap_2()
            .child(Button::new(label, label).variant(ButtonVariant::Outline).size(size))
            .child(
                Button::new((label, 1usize), "")
                    .variant(ButtonVariant::Outline)
                    .size(size)
                    .icon_only()
                    .leading(icon(ARROW_UP_RIGHT, fg).size(px(icon_size))),
            )
    };
    div()
        .flex()
        .items_start()
        .gap_8()
        .child(row("Extra Small", ButtonSize::Xs))
        .child(row("Small", ButtonSize::Sm))
        .child(row("Default", ButtonSize::Md))
        .child(row("Large", ButtonSize::Lg))
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
