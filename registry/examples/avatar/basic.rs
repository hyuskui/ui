//! Basic
//!
//! An image with initials to show while it loads or if it fails.
//! @order 1

use gpui::prelude::*;

use crate::ui::avatar::Avatar;

pub fn avatar_basic() -> impl IntoElement {
    Avatar::new("CN").src("https://avatars.githubusercontent.com/u/124599?v=4").grayscale(true)
}
