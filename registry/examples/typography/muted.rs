//! Muted
//!
//! `Typography::muted` is small secondary text, such as hints.
//! @order 13

use gpui::prelude::*;

use crate::ui::typography::Typography;

pub fn typography_muted() -> impl IntoElement {
    Typography::muted("Enter your email address.")
}
