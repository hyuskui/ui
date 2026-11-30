//! Lead
//!
//! `Typography::lead` is a larger, muted intro paragraph.
//! @order 10

use gpui::{div, prelude::*, px};

use crate::ui::typography::Typography;

pub fn typography_lead() -> impl IntoElement {
    div().w(px(480.0)).child(Typography::lead("A modal dialog that interrupts the user with important content and expects a response."))
}
