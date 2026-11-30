//! h3
//!
//! `Typography::h3` heads a subsection.
//! @order 3

use gpui::prelude::*;

use crate::ui::typography::Typography;

pub fn typography_h3() -> impl IntoElement {
    Typography::h3("The Joke Tax")
}
