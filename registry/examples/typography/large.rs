//! Large
//!
//! `Typography::large` is emphasized text a step above body size.
//! @order 11

use gpui::prelude::*;

use crate::ui::typography::Typography;

pub fn typography_large() -> impl IntoElement {
    Typography::large("Are you absolutely sure?")
}
