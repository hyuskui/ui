//! Group
//!
//! `KbdGroup` keeps the keys of one shortcut together. Plain text such as `"+"` or `"then"` can
//! sit between them.
//! @order 1

use gpui::{div, prelude::*};

use crate::ui::kbd::{Kbd, KbdGroup};

pub fn kbd_group() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_sm()
                .child("Use")
                .child(KbdGroup::new().child(Kbd::new("Ctrl")).child("+").child(Kbd::new("B")))
                .child("to toggle the sidebar."),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_sm()
                .child("Press")
                .child(KbdGroup::new().child(Kbd::new("G")).child("then").child(Kbd::new("I")))
                .child("to open the inbox."),
        )
}
