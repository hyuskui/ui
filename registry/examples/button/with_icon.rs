//! With Icon
//!
//! `leading` and `trailing` put an icon before or after the label. SVGs don't inherit the text
//! color, so tint each icon to match the variant.
//! @order 9

use gpui::{div, prelude::*, px, svg, App, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::icons::{GIT_BRANCH, GIT_FORK};

pub fn button_with_icon(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Button::new("new-branch", "New Branch")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .leading(icon(GIT_BRANCH, fg)),
        )
        .child(
            Button::new("fork", "Fork")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .trailing(icon(GIT_FORK, fg)),
        )
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
