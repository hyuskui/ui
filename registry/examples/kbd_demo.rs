use gpui::{div, prelude::*};

use crate::ui::kbd::Kbd;

pub fn kbd_demo() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_1()
        .text_sm()
        .child("Open the command palette with")
        .child(Kbd::new("Ctrl"))
        .child(Kbd::new("K"))
}
