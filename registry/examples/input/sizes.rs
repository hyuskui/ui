//! Sizes
//!
//! `font_size` sets the text size, and the field grows to fit it.
//! @order 14

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::input::TextInput;

pub fn input_sizes(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let name = window.use_keyed_state("input-sizes-14", cx, |_, cx| TextInput::new(cx).default_value("Peggy Young"));
    let team = window.use_keyed_state("input-sizes-20", cx, |_, cx| {
        TextInput::new(cx).font_size(px(20.)).default_value("Peggy's typography group")
    });
    let title = window.use_keyed_state("input-sizes-28", cx, |_, cx| {
        TextInput::new(cx).font_size(px(28.)).default_value("Jumping qualify")
    });

    div().w(px(320.)).flex().flex_col().gap_4().child(name).child(team).child(title)
}
