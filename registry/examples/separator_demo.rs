use gpui::{div, prelude::*, px};

use crate::ui::separator::Separator;

pub fn separator_demo() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .w(px(280.0))
        .child(div().text_sm().child("hyuskui"))
        .child(Separator::horizontal())
        .child(
            div()
                .flex()
                .h(px(20.0))
                .gap_3()
                .text_sm()
                .child("Docs")
                .child(Separator::vertical())
                .child("Components")
                .child(Separator::vertical())
                .child("GitHub"),
        )
}
