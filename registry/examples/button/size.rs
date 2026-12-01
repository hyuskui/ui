//! Size
//!
//! `ButtonSize::Xs`, `Compact`, `Sm`, `Md` (the default) and `Lg`. Add `icon_only()` for a square button
//! that matches the height of each size.
//! @order 1

use gpui::{div, prelude::*, px, svg, App, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::icons::ARROW_UP_RIGHT;

pub fn button_size(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    let row = |label: &'static str, size: ButtonSize| {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(Button::new(label, label).variant(ButtonVariant::Outline).size(size))
            .child(
                Button::new((label, 1usize), "")
                    .variant(ButtonVariant::Outline)
                    .size(size)
                    .icon_only()
                    .leading(icon(ARROW_UP_RIGHT, fg)),
            )
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap_6()
        .child(row("Extra Small", ButtonSize::Xs))
        .child(row("Small", ButtonSize::Sm))
        .child(row("Default", ButtonSize::Md))
        .child(row("Large", ButtonSize::Lg))
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
