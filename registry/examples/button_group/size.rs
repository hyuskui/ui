//! Size
//!
//! `size` on the group sets the height and padding of every segment, from `ButtonSize::Xs` to `Lg`.
//! @order 2

use gpui::{div, prelude::*, px, svg, App, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::ButtonSize;
use crate::ui::button_group::{ButtonGroup, GroupButton};

const PLUS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"#;

pub fn button_group_size(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    let group = |id: &'static str, size: ButtonSize| {
        ButtonGroup::new(id)
            .size(size)
            .child(GroupButton::new(id))
            .child(GroupButton::new("Button"))
            .child(GroupButton::new("Group"))
            .child(GroupButton::new("").icon_only().leading(icon(PLUS, fg)))
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap_6()
        .child(group("Small", ButtonSize::Sm))
        .child(group("Default", ButtonSize::Md))
        .child(group("Large", ButtonSize::Lg))
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
