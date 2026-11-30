//! List
//!
//! `Typography::list` renders a bulleted list from any iterator of strings.
//! @order 8

use gpui::prelude::*;

use crate::ui::typography::Typography;

pub fn typography_list() -> impl IntoElement {
    Typography::list([
        "1st level of puns: 5 gold coins",
        "2nd level of jokes: 10 gold coins",
        "3rd level of one-liners: 20 gold coins",
    ])
}
