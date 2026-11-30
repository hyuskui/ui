//! Collapsed
//!
//! `ellipsis` stands in for the middle levels of a deep trail to save space.
//! @order 4

use gpui::prelude::*;

use crate::ui::breadcrumb::Breadcrumb;

pub fn breadcrumb_collapsed() -> impl IntoElement {
    Breadcrumb::new("breadcrumb-collapsed")
        .item("Home")
        .ellipsis()
        .item("Components")
        .item("Breadcrumb")
}
