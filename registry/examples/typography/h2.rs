//! h2
//!
//! `Typography::h2` starts a section and draws a rule under it.
//! @order 2

use gpui::{div, prelude::*, px};

use crate::ui::typography::Typography;

pub fn typography_h2() -> impl IntoElement {
    div().w(px(560.0)).child(Typography::h2("The People of the Kingdom"))
}
