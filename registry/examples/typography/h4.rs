//! h4
//!
//! `Typography::h4` is the smallest heading.
//! @order 4

use gpui::prelude::*;

use crate::ui::typography::Typography;

pub fn typography_h4() -> impl IntoElement {
    Typography::h4("People stopped telling jokes")
}
