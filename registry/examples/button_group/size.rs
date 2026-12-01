//! Size
//!
//! `size` on the group sets the height and padding of every control, from `ButtonSize::Xs` to
//! `Lg`.
//! @order 2

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::icons::PLUS;
use crate::theme::ActiveTheme;
use crate::ui::button::ButtonSize;
use crate::ui::button_group::{ButtonGroup, GroupButton};

pub fn button_group_size(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    let group = |id: &'static str, label: &'static str, size: ButtonSize| {
        ButtonGroup::new(id)
            .size(size)
            .child(GroupButton::new(label))
            .child(GroupButton::new("Button"))
            .child(GroupButton::new("Group"))
            .child(
                GroupButton::new("")
                    .icon_only()
                    .leading(svg().data(PLUS).flex_none().size(px(16.0)).text_color(fg)),
            )
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap_8()
        .child(group("small", "Small", ButtonSize::Sm))
        .child(group("default", "Default", ButtonSize::Md))
        .child(group("large", "Large", ButtonSize::Lg))
}
