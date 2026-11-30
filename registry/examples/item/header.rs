//! Header
//!
//! `header` puts full-width content, such as a cover image, on its own line above the title.
//! @order 7

use gpui::{div, linear_color_stop, linear_gradient, prelude::*, px, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::item::{Item, ItemVariant};

const MODELS: [(&str, &str, u32, u32); 3] = [
    ("v0-1.5-sm", "Everyday tasks and UI generation.", 0x6366f1, 0xa855f7),
    ("v0-1.5-lg", "Advanced thinking or reasoning.", 0xf97316, 0xef4444),
    ("v0-2.0-mini", "Open Source model for everyone.", 0x14b8a6, 0x22c55e),
];

pub fn item_header(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .flex()
        .gap_4()
        .children(MODELS.into_iter().map(|(title, description, from, to)| {
            div().w(px(200.0)).child(
                Item::new(title)
                    .description(description)
                    .variant(ItemVariant::Outline)
                    .header(
                        div()
                            .w_full()
                            .h(px(100.0))
                            .rounded(theme.radius)
                            .bg(linear_gradient(
                                135.0,
                                linear_color_stop(rgb(from), 0.0),
                                linear_color_stop(rgb(to), 1.0),
                            )),
                    ),
            )
        }))
}
