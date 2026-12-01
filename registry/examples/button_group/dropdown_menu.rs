//! Dropdown Menu
//!
//! `wrap` makes one button the trigger of a `DropdownMenu`, here the chevron of a split button.
//! @order 8

use gpui::{prelude::*, px, svg, Context, Hsla, Svg, Window};

use crate::icons::{CHECK, CHEVRON_DOWN, COPY, SHARE, TRASH, TRIANGLE_ALERT, USER_ROUND_X, VOLUME_OFF};
use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::popover::Align;

#[derive(Default)]
pub struct ButtonGroupDropdownMenu {
    open: bool,
}

impl Render for ButtonGroupDropdownMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, muted_fg, destructive) = (theme.foreground, theme.muted_foreground, theme.destructive);
        let open = self.open;
        let on_open = cx.listener(|this, open: &bool, _, cx| {
            this.open = *open;
            cx.notify();
        });
        let chevron = GroupButton::new("")
            .trailing(icon(CHEVRON_DOWN, fg))
            .wrap(move |button| {
                DropdownMenu::new("follow-menu", open)
                    .align(Align::End)
                    .width(px(176.0))
                    .trigger(button)
                    .on_open_change(on_open)
                    .item(MenuItem::new("Mute Conversation").icon(icon(VOLUME_OFF, muted_fg)))
                    .item(MenuItem::new("Mark as Read").icon(icon(CHECK, muted_fg)))
                    .item(MenuItem::new("Report Conversation").icon(icon(TRIANGLE_ALERT, muted_fg)))
                    .item(MenuItem::new("Block User").icon(icon(USER_ROUND_X, muted_fg)))
                    .item(MenuItem::new("Share Conversation").icon(icon(SHARE, muted_fg)))
                    .item(MenuItem::new("Copy Conversation").icon(icon(COPY, muted_fg)))
                    .separator()
                    .item(MenuItem::new("Delete Conversation").icon(icon(TRASH, destructive)).destructive(true))
                    .into_any_element()
            });
        ButtonGroup::new("follow").child(GroupButton::new("Follow")).child(chevron)
    }
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
