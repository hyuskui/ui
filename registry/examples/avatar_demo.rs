use gpui::{div, prelude::*, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarGroup};

// shadcn uses github.com/<user>.png, but that redirect sends no CORS headers, so the browser
// can't follow it; these are the avatar URLs it redirects to.
const SHADCN: &str = "https://avatars.githubusercontent.com/u/124599?v=4";
const MAXLEITER: &str = "https://avatars.githubusercontent.com/u/8675906?v=4";
const EVILRABBIT: &str = "https://avatars.githubusercontent.com/u/6880091?v=4";

pub fn avatar_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // bg-green-600, dark:bg-green-800.
    let online = if cx.theme().background.l < 0.5 { rgb(0x166534) } else { rgb(0x16a34a) };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_12()
        .child(Avatar::new("CN").src(SHADCN).grayscale(true))
        .child(Avatar::new("ER").src(EVILRABBIT).badge_color(online))
        .child(
            AvatarGroup::new()
                .child(Avatar::new("CN").src(SHADCN).grayscale(true))
                .child(Avatar::new("LR").src(MAXLEITER).grayscale(true))
                .child(Avatar::new("ER").src(EVILRABBIT).grayscale(true))
                .count(3),
        )
}
