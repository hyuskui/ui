//! Horizontal
//!
//! `axis(ScrollAxis::Horizontal)` scrolls a row of content sideways, with the bar along the
//! bottom.
//! @order 1

use gpui::{div, img, prelude::*, px, App, FontWeight, ObjectFit, Window};

use crate::theme::ActiveTheme;
use crate::ui::scroll_area::{ScrollArea, ScrollAxis};

const WORKS: [(&str, &str); 3] = [
    (
        "Ornella Binni",
        "https://images.unsplash.com/photo-1465869185982-5a1a7522cbcb?auto=format&fit=crop&w=300&q=80",
    ),
    (
        "Tom Byrom",
        "https://images.unsplash.com/photo-1548516173-3cabfa4607e9?auto=format&fit=crop&w=300&q=80",
    ),
    (
        "Vladimir Malyavko",
        "https://images.unsplash.com/photo-1494337480532-3725c85fd2ab?auto=format&fit=crop&w=300&q=80",
    ),
];

pub fn scroll_area_horizontal(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let radius = theme.radius - px(2.0);

    ScrollArea::new("scroll-area-horizontal")
        .axis(ScrollAxis::Horizontal)
        .w(px(384.0))
        .rounded(radius)
        .border_1()
        .border_color(theme.border)
        .child(div().flex().gap_4().p_4().children(WORKS.into_iter().map(|(artist, art)| {
            div()
                .flex_none()
                .flex()
                .flex_col()
                .child(
                    div()
                        .w(px(300.0))
                        .h(px(400.0))
                        .rounded(radius)
                        .overflow_hidden()
                        .bg(theme.muted)
                        .child(img(art).size_full().object_fit(ObjectFit::Cover)),
                )
                .child(
                    div()
                        .flex()
                        .pt_2()
                        .text_xs()
                        .line_height(px(16.0))
                        .text_color(theme.muted_foreground)
                        .child("Photo by\u{a0}")
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.foreground)
                                .child(artist),
                        ),
                )
        })))
}
