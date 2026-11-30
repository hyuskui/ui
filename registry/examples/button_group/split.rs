//! Split
//!
//! A split button: a main action joined to an icon-only secondary action, separated by the
//! group's hairline.
//! @order 5

use gpui::{prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::ButtonVariant;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::icons::PLUS;

pub fn button_group_split(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().secondary_foreground;
    ButtonGroup::new("split")
        .variant(ButtonVariant::Secondary)
        .child(GroupButton::new("Button"))
        .child(
            GroupButton::new("")
                .icon_only()
                .leading(svg().data(PLUS).flex_none().size(px(16.0)).text_color(fg)),
        )
}
