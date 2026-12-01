//! Avatar
//!
//! An `Avatar` or `AvatarGroup` as the media puts people at the start of the row.
//! @order 4

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, PLUS};
use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarGroup, AvatarSize};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemVariant};

// shadcn uses github.com/<user>.png, but that redirect sends no CORS headers, so the browser
// can't follow it; these are the avatar URLs it redirects to.
pub fn item_avatar(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .w(px(512.0))
        .flex()
        .flex_col()
        .gap_6()
        .child(
            Item::new("Evil Rabbit")
                .description("Last seen 5 months ago")
                .variant(ItemVariant::Outline)
                .media(Avatar::new("ER").src("https://avatars.githubusercontent.com/u/6880091?v=4").size(AvatarSize::Lg))
                .actions(
                    Button::new("item-avatar-invite", "")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Compact)
                        .icon_only()
                        .rounded_full()
                        .leading(icon(PLUS).text_color(fg)),
                ),
        )
        .child(
            Item::new("No Team Members")
                .description("Invite your team to collaborate on this project.")
                .variant(ItemVariant::Outline)
                .media(
                    AvatarGroup::new()
                        .child(Avatar::new("CN").src("https://avatars.githubusercontent.com/u/124599?v=4").grayscale(true))
                        .child(Avatar::new("LR").src("https://avatars.githubusercontent.com/u/8675906?v=4").grayscale(true))
                        .child(Avatar::new("ER").src("https://avatars.githubusercontent.com/u/6880091?v=4").grayscale(true)),
                )
                .actions(
                    Button::new("item-avatar-team-invite", "Invite")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Compact),
                ),
        )
}
