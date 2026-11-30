//! Small
//!
//! `Typography::small` is compact medium-weight text for labels.
//! @order 12

use gpui::prelude::*;

use crate::ui::typography::Typography;

pub fn typography_small() -> impl IntoElement {
    Typography::small("Email address")
}
