//! Icon
//!
//! Pass an icon as the media to flag what the row is about.
//! @order 3

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::item::{Item, ItemVariant};

// Lucide's shield-alert. GPUI paints SVGs as a mask tinted with the text color.
const SHIELD_ALERT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M12 8v4"/><path d="M12 16h.01"/></svg>"#;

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
