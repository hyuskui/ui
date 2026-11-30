//! Dropdown
//!
//! Items work as rich rows inside a `Popover`, here a people picker. Wrap each one in a
//! clickable div to handle selection.
//! @order 8

use gpui::{div, prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::item::{Item, ItemSize};
use crate::ui::popover::Popover;

// Lucide's chevron-down. GPUI paints SVGs as a mask tinted with the text color.
const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;

const PEOPLE: [(&str, &str, &str); 3] = [
    ("shadcn", "shadcn@vercel.com", "SC"),
    ("maxleiter", "maxleiter@vercel.com", "ML"),
    ("evilrabbit", "evilrabbit@vercel.com", "ER"),
];

#[derive(Default)]
pub struct ItemDropdown {
    open: bool,
    selected: Option<usize>,
}

impl Render for ItemDropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Cloned so the row listeners below can borrow `cx` mutably.
        let theme = cx.theme().clone();
        let label = self.selected.map_or("Select", |ix| PEOPLE[ix].0);

        let trigger = div()
            .id("item-dropdown-trigger")
            .h(px(36.0))
            .w(px(256.0))
            .px_3()
            .flex()
            .items_center()
            .justify_between()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.input)
            .bg(theme.background)
            .shadow_xs()
            .text_sm()
            .text_color(theme.foreground)
            .cursor_pointer()
            .child(label)
            .child(svg().data(CHEVRON_DOWN).size(px(16.0)).text_color(theme.muted_foreground));

        let accent = theme.accent;
        let rows = PEOPLE.into_iter().enumerate().map(|(ix, (name, email, initials))| {
            div()
                .id(("item-dropdown-row", ix))
                .rounded(theme.radius)
                .cursor_pointer()
                .hover(move |style| style.bg(accent))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected = Some(ix);
                    this.open = false;
                    cx.notify();
                }))
                .child(
                    Item::new(name)
                        .description(email)
                        .size(ItemSize::Xs)
                        .media(Avatar::new(initials).size(AvatarSize::Sm)),
                )
        });

        // Top-aligned so the popover has room to open downward in the preview.
        div().h(px(300.0)).w(px(256.0)).child(
            Popover::new("item-dropdown", self.open)
                .trigger(trigger)
                .width(px(256.0))
                .padded(false)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .child(div().p_1().flex().flex_col().children(rows)),
        )
    }
}
