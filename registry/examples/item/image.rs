//! Image
//!
//! Use a thumbnail as the media, such as album art. Gradients stand in for the artwork here.
//! @order 5

use gpui::{div, linear_color_stop, linear_gradient, prelude::*, px, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::item::{Item, ItemVariant};

const SONGS: [(&str, &str, &str, u32, u32); 3] = [
    ("Midnight City Lights", "Neon Dreams", "3:45", 0x6366f1, 0xec4899),
    ("Coffee Shop Conversations", "The Morning Brew", "4:05", 0xf59e0b, 0xb45309),
    ("Digital Rain", "Cyber Symphony", "3:30", 0x10b981, 0x0ea5e9),
];

pub fn item_image(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .w(px(440.0))
        .flex()
        .flex_col()
        .gap_3()
        .children(SONGS.into_iter().map(|(title, artist, duration, from, to)| {
            Item::new(title)
                .description(artist)
                .variant(ItemVariant::Outline)
                .media(
                    div()
                        .size(px(40.0))
                        .rounded(theme.radius)
                        .bg(linear_gradient(
                            135.0,
                            linear_color_stop(rgb(from), 0.0),
                            linear_color_stop(rgb(to), 1.0),
                        )),
                )
                .actions(div().text_color(theme.muted_foreground).child(duration))
        }))
}
