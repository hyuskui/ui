//! Menu
//!
//! Vertical separators between menu entries that each have a title and a description.
//! @order 2

use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::separator::Separator;

pub fn separator_menu(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let entry = |title: &'static str, description: &'static str| {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().font_weight(FontWeight::MEDIUM).child(title))
            .child(div().text_xs().line_height(px(16.0)).text_color(muted).child(description))
    };
    div()
        .flex()
        .items_center()
        .gap_4()
        .text_sm()
        .line_height(px(20.0))
        .child(entry("Settings", "Manage preferences"))
        .child(Separator::vertical())
        .child(entry("Account", "Profile & security"))
        .child(Separator::vertical())
        .child(entry("Help", "Support & docs"))
}
