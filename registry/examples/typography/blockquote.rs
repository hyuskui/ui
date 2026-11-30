//! Blockquote
//!
//! `Typography::blockquote` sets a quotation in italics behind a left rule.
//! @order 6

use gpui::{div, prelude::*, px};

use crate::ui::typography::Typography;

pub fn typography_blockquote() -> impl IntoElement {
    div().w(px(480.0)).child(Typography::blockquote("\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\""))
}
