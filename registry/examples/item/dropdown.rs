//! Dropdown
//!
//! Items work as rich rows inside a menu, here a people picker. Wrap each one in a clickable
//! row to handle selection.
//! @order 9
//! @height 300

use gpui::{div, prelude::*, px, Context, Window};

use crate::icons::{icon, CHEVRON_DOWN};
use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::item::{Item, ItemSize};
use crate::ui::popover::{Align, Popover};

// shadcn uses github.com/<user>.png, but that redirect sends no CORS headers, so the browser
// can't follow it; these are the avatar URLs it redirects to.
const PEOPLE: [(&str, &str, &str); 3] = [
    ("shadcn", "https://avatars.githubusercontent.com/u/124599?v=4", "shadcn@vercel.com"),
    ("maxleiter", "https://avatars.githubusercontent.com/u/8675906?v=4", "maxleiter@vercel.com"),
    ("evilrabbit", "https://avatars.githubusercontent.com/u/6880091?v=4", "evilrabbit@vercel.com"),
];

#[derive(Default)]
pub struct ItemDropdown {
    open: bool,
}

impl Render for ItemDropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, accent) = (theme.foreground, theme.accent);

        let rows = PEOPLE.into_iter().enumerate().map(|(ix, (username, avatar, email))| {
            // A menu row pads its content, so the item inside drops its own padding.
            div()
                .id(("item-dropdown-row", ix))
                .px(px(6.0))
                .py_1()
                .rounded(px(8.0))
                .cursor_pointer()
                .hover(move |style| style.bg(accent))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.open = false;
                    cx.notify();
                }))
                .child(
                    Item::new(username)
                        .description(email)
                        .size(ItemSize::Xs)
                        .padding(px(0.0))
                        .description_leading(1.0)
                        .media(Avatar::new(&username[..1]).src(avatar).grayscale(true).size(AvatarSize::Custom(px(26.0)))),
                )
        });

        div().h(px(300.0)).w(px(256.0)).flex().items_start().justify_end().child(
            Popover::new("item-dropdown", self.open)
                .trigger(
                    Button::new("item-dropdown-trigger", "Select")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .trailing(icon(CHEVRON_DOWN).text_color(fg)),
                )
                .align(Align::End)
                .width(px(192.0))
                .padded(false)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .child(div().p_1().flex().flex_col().children(rows)),
        )
    }
}
