//! Badge
//!
//! `badge` adds a status dot at the bottom right in the theme's primary color; `badge_color` picks
//! your own, such as green for online.
//! @order 1

use gpui::{div, prelude::*, rgb};

use crate::ui::avatar::Avatar;

pub fn avatar_badge() -> impl IntoElement {
    div()
        .flex()
        .gap_4()
        .child(Avatar::new("HK").badge())
        .child(Avatar::new("ZD").badge_color(rgb(0x16a34a)))
        .child(Avatar::new("FR").badge_color(rgb(0xdc2626)))
}
