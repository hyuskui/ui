//! Link
//!
//! `on_click` makes the whole row a link, with a pointer cursor and a muted background on hover.
//! @order 8

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, CHEVRON_RIGHT, EXTERNAL_LINK};
use crate::theme::ActiveTheme;
use crate::ui::item::{Item, ItemVariant};

pub fn item_link(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .w(px(448.0))
        .flex()
        .flex_col()
        .gap_4()
        .child(
            Item::new("Visit our documentation")
                .description("Learn how to get started with our components.")
                .actions(icon(CHEVRON_RIGHT).text_color(fg))
                .on_click(|_, _, cx| cx.open_url("https://ui.hyuskui.com/docs")),
        )
        .child(
            Item::new("External resource")
                .description("Opens in a new tab with security attributes.")
                .variant(ItemVariant::Outline)
                .actions(icon(EXTERNAL_LINK).text_color(fg))
                .on_click(|_, _, cx| cx.open_url("https://ui.hyuskui.com")),
        )
}
