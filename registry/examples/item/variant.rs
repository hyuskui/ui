//! Variant
//!
//! `ItemVariant::Default` has no border or fill, `Outline` adds a border and `Muted` a soft
//! background for secondary content.
//! @order 1

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, INBOX};
use crate::theme::ActiveTheme;
use crate::ui::item::{Item, ItemVariant};

const VARIANTS: [(ItemVariant, &str, &str); 3] = [
    (ItemVariant::Default, "Default Variant", "Transparent background with no border."),
    (ItemVariant::Outline, "Outline Variant", "Outlined style with a visible border."),
    (ItemVariant::Muted, "Muted Variant", "Muted background for secondary content."),
];

pub fn item_variant(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .w(px(448.0))
        .flex()
        .flex_col()
        .gap_6()
        .children(VARIANTS.into_iter().map(|(variant, title, description)| {
            Item::new(title)
                .description(description)
                .variant(variant)
                .media(icon(INBOX).text_color(fg))
        }))
}
