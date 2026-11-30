//! Variant
//!
//! `ItemVariant::Default` has no border or fill, `Outline` adds a border and `Muted` a soft
//! background for secondary content.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemVariant};

const VARIANTS: [(ItemVariant, &str, &str); 3] = [
    (ItemVariant::Default, "Default Variant", "Transparent background with no border."),
    (ItemVariant::Outline, "Outline Variant", "Outlined style with a visible border."),
    (ItemVariant::Muted, "Muted Variant", "Muted background for secondary content."),
];

pub fn item_variant() -> impl IntoElement {
    div()
        .w(px(440.0))
        .flex()
        .flex_col()
        .gap_3()
        .children(VARIANTS.into_iter().enumerate().map(|(ix, (variant, title, description))| {
            Item::new(title)
                .description(description)
                .variant(variant)
                .actions(
                    Button::new(("item-variant-open", ix), "Open")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm),
                )
        }))
}
