use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::separator::Separator;

pub fn separator_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap_4()
        .text_sm()
        .line_height(px(20.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(div().line_height(px(14.0)).font_weight(FontWeight::MEDIUM).child("shadcn/ui"))
                .child(div().text_color(muted).child("The Foundation for your Design System")),
        )
        .child(Separator::horizontal())
        .child(div().child(
            "A set of beautifully designed components that you can customize, extend, and build on.",
        ))
}
