use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::scroll_area::ScrollArea;
use crate::ui::separator::Separator;

pub fn scroll_area_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    // `h-72 w-48 rounded-md border`.
    ScrollArea::new("scroll-area-demo")
        .h(px(288.0))
        .w(px(192.0))
        .rounded(theme.radius - px(2.0))
        .border_1()
        .border_color(theme.border)
        .child(
            div()
                .p_4()
                .text_sm()
                .line_height(px(20.0))
                .child(
                    div()
                        .mb_4()
                        .line_height(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .child("Tags"),
                )
                .children((1..=50).rev().map(|n| {
                    div()
                        .child(div().child(format!("v1.2.0-beta.{n}")))
                        .child(div().my_2().child(Separator::horizontal()))
                })),
        )
}
