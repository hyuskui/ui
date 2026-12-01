//! Custom separator
//!
//! `separator` takes a closure that builds the element drawn between crumbs, here a dot in place
//! of the chevron.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;

pub fn breadcrumb_custom_separator(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let color = cx.theme().muted_foreground;
    Breadcrumb::new("breadcrumb-custom-separator")
        .item("Home")
        .item("Components")
        .item("Breadcrumb")
        .separator(move || dot(color))
}

/// Lucide's dot at 14px: a 2.3px disc in the middle of the icon's box.
fn dot(color: gpui::Hsla) -> impl IntoElement {
    div()
        .flex_none()
        .size(px(14.0))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(14.0 * 4.0 / 24.0)).rounded_full().bg(color))
}
