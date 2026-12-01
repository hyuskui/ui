//! Badge
//!
//! `badge` adds a status dot at the bottom right in the theme's primary color; `badge_color` picks
//! your own, such as green for online.
//! @order 2

use gpui::{prelude::*, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::Avatar;

pub fn avatar_badge(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // bg-green-600, dark:bg-green-800.
    let online = if cx.theme().background.l < 0.5 { rgb(0x166534) } else { rgb(0x16a34a) };
    Avatar::new("CN").src("https://avatars.githubusercontent.com/u/124599?v=4").badge_color(online)
}
