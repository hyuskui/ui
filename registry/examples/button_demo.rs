use gpui::{div, prelude::*, px, svg, App, Window};

use crate::icons::ARROW_UP;
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};

pub fn button_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(Button::new("button", "Button").variant(ButtonVariant::Outline))
        .child(
            Button::new("submit", "")
                .variant(ButtonVariant::Outline)
                .icon_only()
                .leading(svg().data(ARROW_UP).flex_none().size(px(16.0)).text_color(fg)),
        )
}
