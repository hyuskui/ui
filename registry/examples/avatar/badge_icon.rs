//! Badge with Icon
//!
//! `badge_icon` puts an icon in the badge, such as a plus to follow someone.
//! @order 3

use gpui::prelude::*;

use crate::icons::PLUS;
use crate::ui::avatar::Avatar;

pub fn avatar_badge_icon() -> impl IntoElement {
    Avatar::new("PP")
        .src("https://avatars.githubusercontent.com/u/23707420?v=4")
        .grayscale(true)
        .badge_icon(PLUS)
}
