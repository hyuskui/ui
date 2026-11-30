//! With Icon
//!
//! `leading` and `trailing` put an icon before or after the label. SVGs don't inherit the text
//! color, so tint each icon to match the variant.
//! @order 9

use gpui::{div, prelude::*, px, svg, App, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};

const GIT_BRANCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="6" x2="6" y1="3" y2="15"/><circle cx="18" cy="6" r="3"/><circle cx="6" cy="18" r="3"/><path d="M18 9a9 9 0 0 1-9 9"/></svg>"#;
const GIT_FORK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><circle cx="18" cy="6" r="3"/><path d="M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9"/><path d="M12 12v3"/></svg>"#;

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
