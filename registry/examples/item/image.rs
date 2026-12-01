//! Image
//!
//! Use a thumbnail as the media, such as album art.
//! @order 5

use gpui::{div, linear_color_stop, linear_gradient, prelude::*, px, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::item::{Item, ItemVariant};

struct Song {
    title: &'static str,
    artist: &'static str,
    album: &'static str,
    duration: &'static str,
    /// The album art's gradient, top left to bottom right.
    art: (u32, u32),
}

// shadcn's art is avatar.vercel.sh/<title> in grayscale, a diagonal gradient per name. That
// service sends no CORS headers, so the browser can't load it here; these are its gradients for
// each title, already converted to gray.
const MUSIC: [Song; 3] = [
    Song { title: "Midnight City Lights", artist: "Neon Dreams", album: "Electric Nights", duration: "3:45", art: (0x393939, 0xa0a0a0) },
    Song { title: "Coffee Shop Conversations", artist: "The Morning Brew", album: "Urban Stories", duration: "4:05", art: (0x474747, 0xd1d1d1) },
    Song { title: "Digital Rain", artist: "Cyber Symphony", album: "Binary Beats", duration: "3:30", art: (0x3c3c3c, 0xb2b2b2) },
];

pub fn item_image(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted_fg = cx.theme().muted_foreground;
    div()
        .w(px(448.0))
        .flex()
        .flex_col()
        .gap_4()
        .children(MUSIC.iter().map(|song| {
            Item::new(format!("{} - ", song.title))
                .title_suffix(song.album)
                .description(song.artist)
                .variant(ItemVariant::Outline)
                .media(div().size(px(40.0)).rounded(px(6.0)).bg(linear_gradient(
                    135.0,
                    linear_color_stop(rgb(song.art.0), 0.0),
                    linear_color_stop(rgb(song.art.1), 1.0),
                )))
                .actions(div().line_height(px(21.0)).text_color(muted_fg).child(song.duration))
                .on_click(|_, _, _| {})
        }))
}
