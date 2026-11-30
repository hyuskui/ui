//! Basic
//!
//! A plain trail of links. The last item is the current page.
//! @order 1

use gpui::prelude::*;

use crate::ui::breadcrumb::Breadcrumb;

pub fn breadcrumb_basic() -> impl IntoElement {
    Breadcrumb::new("breadcrumb-basic")
        .item("Home")
        .item("Components")
        .item("Breadcrumb")
}
