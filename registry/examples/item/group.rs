//! Group
//!
//! Stack items in a bordered container with a `Separator` between them to form a list.
//! @order 6

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::Avatar;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemSize};
use crate::ui::separator::Separator;

const PEOPLE: [(&str, &str, &str); 3] = [
    ("shadcn", "shadcn@vercel.com", "SC"),
    ("maxleiter", "maxleiter@vercel.com", "ML"),
    ("evilrabbit", "evilrabbit@vercel.com", "ER"),
];

pub fn item_group(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let mut list = div()
        .w(px(440.0))
        .flex()
        .flex_col()
        .rounded(theme.radius * 1.5)
        .border_1()
        .border_color(theme.border);
    for (ix, (name, email, initials)) in PEOPLE.into_iter().enumerate() {
        if ix > 0 {
            list = list.child(Separator::horizontal());
        }
        list = list.child(
            Item::new(name)
                .description(email)
                .size(ItemSize::Sm)
                .media(Avatar::new(initials))
                .actions(
                    Button::new(("item-group-message", ix), "Message")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm),
                ),
        );
    }
    list
}
