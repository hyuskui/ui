//! Size
//!
//! `ItemSize::Md` is the default; `Sm` and `Xs` trim the padding and gaps for dense layouts.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, INBOX};
use crate::theme::ActiveTheme;
use crate::ui::item::{Item, ItemSize, ItemVariant};

const SIZES: [(ItemSize, &str, &str); 3] = [
    (ItemSize::Md, "Default Size", "The standard size for most use cases."),
    (ItemSize::Sm, "Small Size", "A compact size for dense layouts."),
    (ItemSize::Xs, "Extra Small Size", "The most compact size available."),
];

pub fn item_size(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .w(px(448.0))
        .flex()
        .flex_col()
        .gap_6()
        .children(SIZES.into_iter().map(|(size, title, description)| {
            Item::new(title)
                .description(description)
                .variant(ItemVariant::Outline)
                .size(size)
                .media(icon(INBOX).text_color(fg))
        }))
}
