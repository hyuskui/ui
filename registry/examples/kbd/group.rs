//! Group
//!
//! `KbdGroup` keeps the keys of a shortcut together, in a line of text.
//! @order 1

use gpui::{div, prelude::*, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::kbd::{Kbd, KbdGroup};

pub fn kbd_group(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_1()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child("Use")
        .child(KbdGroup::new().child(Kbd::new("Ctrl + B")).child(Kbd::new("Ctrl + K")))
        .child("to open the command palette")
}
