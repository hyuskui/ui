//! Icon
//!
//! Pass an icon as the media to flag what the row is about.
//! @order 3

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::item::{Item, ItemVariant};
use crate::icons::SHIELD_ALERT;

pub fn item_icon(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div().w(px(440.0)).child(
        Item::new("Security Alert")
            .description("New login detected from unknown device.")
            .variant(ItemVariant::Outline)
            .media(svg().data(SHIELD_ALERT).size(px(20.0)).text_color(theme.foreground))
            .actions(Button::new("item-icon-review", "Review").size(ButtonSize::Sm)),
    )
}
