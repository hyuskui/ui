//! Split
//!
//! A split button: a main action and an icon-only secondary action, divided by a separator.
//! @order 5

use gpui::{prelude::*, px, svg, App, Window};

use crate::icons::PLUS;
use crate::theme::ActiveTheme;
use crate::ui::button::ButtonVariant;
use crate::ui::button_group::{ButtonGroup, GroupButton};

pub fn button_group_split(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().secondary_foreground;
    ButtonGroup::new("split")
        .variant(ButtonVariant::Secondary)
        .child(GroupButton::new("Button"))
        .separator()
        .child(
            GroupButton::new("")
                .icon_only()
                .leading(svg().data(PLUS).flex_none().size(px(16.0)).text_color(fg)),
        )
}
