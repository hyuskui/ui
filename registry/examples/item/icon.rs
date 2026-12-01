//! Icon
//!
//! Pass an icon as the media to flag what the row is about.
//! @order 3

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, SHIELD_ALERT};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemVariant};

pub fn item_icon(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div().w(px(512.0)).child(
        Item::new("Security Alert")
            .description("New login detected from unknown device.")
            .variant(ItemVariant::Outline)
            .media(icon(SHIELD_ALERT).text_color(fg))
            .actions(
                Button::new("item-icon-review", "Review")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Compact),
            ),
    )
}
