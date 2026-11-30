//! Paragraph
//!
//! `Typography::p` is body text with relaxed line height.
//! @order 5

use gpui::{div, prelude::*, px};

use crate::ui::typography::Typography;

pub fn typography_p() -> impl IntoElement {
    div().w(px(480.0)).child(Typography::p("The king, seeing how much happier his subjects were, realized the error of his ways and repealed the joke tax."))
}
