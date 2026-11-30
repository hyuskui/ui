//! Label
//!
//! `label` puts a caption above the bar and `show_value` adds the percentage on the right.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::progress::Progress;

pub fn progress_label() -> impl IntoElement {
    div()
        .w(px(384.0))
        .child(Progress::new(56.0).label("Upload progress").show_value(true))
}
