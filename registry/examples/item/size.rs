//! Size
//!
//! `ItemSize::Md` is the default; `Sm` and `Xs` trim the padding and gaps for dense layouts.
//! @order 2

use gpui::{div, prelude::*, px};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemSize, ItemVariant};

const SIZES: [(ItemSize, &str, &str); 3] = [
    (ItemSize::Md, "Default Size", "The standard size for most use cases."),
    (ItemSize::Sm, "Small Size", "A compact size for dense layouts."),
    (ItemSize::Xs, "Extra Small Size", "The most compact size available."),
];

pub fn item_size() -> impl IntoElement {
    div()
        .w(px(440.0))
        .flex()
        .flex_col()
        .gap_3()
        .children(SIZES.into_iter().enumerate().map(|(ix, (size, title, description))| {
            Item::new(title)
                .description(description)
                .variant(ItemVariant::Outline)
                .size(size)
                .actions(
                    Button::new(("item-size-action", ix), "Action")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm),
                )
        }))
}
