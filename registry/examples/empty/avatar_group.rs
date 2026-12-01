//! Avatar Group
//!
//! Pass an `AvatarGroup` as the media to show who the empty space is waiting on.
//! @order 4

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::icons::PLUS;
use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarGroup};
use crate::ui::button::{Button, ButtonSize};
use crate::ui::empty::Empty;

const PEOPLE: [(&str, &str); 3] = [
    ("CN", "https://avatars.githubusercontent.com/u/124599?v=4"),
    ("LR", "https://avatars.githubusercontent.com/u/8675906?v=4"),
    ("ER", "https://avatars.githubusercontent.com/u/6880091?v=4"),
];

pub fn empty_avatar_group(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div().w(px(638.0)).child(
        Empty::new("No Team Members")
            .description("Invite your team to collaborate on this project.")
            .media(
                AvatarGroup::new().size(px(48.0)).children(
                    PEOPLE
                        .into_iter()
                        .map(|(initials, src)| Avatar::new(initials).src(src).size(px(48.0)).grayscale(true)),
                ),
            )
            .child(
                Button::new("empty-avatar-group-invite", "Invite Members")
                    .size(ButtonSize::Sm)
                    .leading(svg().data(PLUS).size(px(16.0)).text_color(theme.primary_foreground)),
            ),
    )
}
