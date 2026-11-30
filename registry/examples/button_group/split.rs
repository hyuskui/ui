//! Split
//!
//! A split button: a main action joined to an icon-only secondary action, separated by the
//! group's hairline.
//! @order 5

use gpui::{prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::ButtonVariant;
use crate::ui::button_group::{ButtonGroup, GroupButton};

const PLUS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"#;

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
