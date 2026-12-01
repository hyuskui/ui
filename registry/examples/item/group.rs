//! Group
//!
//! Stack items with a gap to form a list.
//! @order 6

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, PLUS};
use crate::theme::ActiveTheme;
use crate::ui::avatar::Avatar;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemVariant};

// shadcn uses github.com/<user>.png, but that redirect sends no CORS headers, so the browser
// can't follow it; these are the avatar URLs it redirects to.
const PEOPLE: [(&str, &str, &str); 3] = [
    ("shadcn", "https://avatars.githubusercontent.com/u/124599?v=4", "shadcn@vercel.com"),
    ("maxleiter", "https://avatars.githubusercontent.com/u/8675906?v=4", "maxleiter@vercel.com"),
    ("evilrabbit", "https://avatars.githubusercontent.com/u/6880091?v=4", "evilrabbit@vercel.com"),
];

pub fn item_group(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap_4()
        .children(PEOPLE.into_iter().enumerate().map(|(ix, (username, avatar, email))| {
            Item::new(username)
                .description(email)
                .variant(ItemVariant::Outline)
                .media(Avatar::new(&username[..1]).src(avatar).grayscale(true))
                .actions(
                    Button::new(("item-group-add", ix), "")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .icon_only()
                        .rounded_full()
                        .leading(icon(PLUS).text_color(fg)),
                )
        }))
}
