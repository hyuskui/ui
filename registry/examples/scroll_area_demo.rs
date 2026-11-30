use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::scroll_area::{ScrollArea, ScrollAxis};
use crate::ui::separator::Separator;

const ARTISTS: [&str; 5] = ["Ornella Binni", "Tom Byrom", "Vladimir Malyavko", "Ana Lima", "Kai Ito"];

pub fn scroll_area_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let (border, muted, muted_fg) = (theme.border, theme.muted, theme.muted_foreground);

    let tags = ScrollArea::new("tags")
        .h(px(288.0))
        .w(px(192.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(border)
        .child(
            div()
                .p_4()
                .child(div().mb_4().text_sm().font_weight(FontWeight::MEDIUM).child("Tags"))
                .children((1..=50).rev().map(|n| {
                    div()
                        .child(div().text_sm().child(format!("v1.2.0-beta.{n}")))
                        .child(div().my_2().child(Separator::horizontal()))
                })),
        );

    let artwork = ScrollArea::new("artwork")
        .axis(ScrollAxis::Horizontal)
        .w(px(384.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(border)
        .child(
            div().flex().gap_4().p_4().children(ARTISTS.iter().map(|artist| {
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().w(px(150.0)).h(px(200.0)).rounded(px(6.0)).bg(muted))
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .text_xs()
                            .text_color(muted_fg)
                            .child("Photo by")
                            .child(div().font_weight(FontWeight::SEMIBOLD).text_color(theme.foreground).child(*artist)),
                    )
            })),
        );

    div().flex().items_center().gap_8().child(tags).child(artwork)
}
