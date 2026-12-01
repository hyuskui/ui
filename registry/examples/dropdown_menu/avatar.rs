//! Avatar
//!
//! Any element can be the trigger. Here an avatar opens the signed-in user's account menu.
//! @order 10

use gpui::{div, prelude::*, px, Context, Window};

use crate::icons::{BADGE_CHECK, BELL, CREDIT_CARD, LOG_OUT};
use crate::ui::avatar::Avatar;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::popover::Align;

const SHADCN: &str = "https://avatars.githubusercontent.com/u/124599?v=4";

#[derive(Default)]
pub struct DropdownMenuAvatar {
    open: bool,
}

impl Render for DropdownMenuAvatar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The menu lines up with the trigger's right edge, so the trigger sits on the right.
        div().h(px(190.0)).w(px(224.0)).flex().justify_end().child(
            DropdownMenu::new("dropdown-menu-avatar", self.open)
                .trigger(
                    Button::new("dropdown-menu-avatar-trigger", "")
                        .variant(ButtonVariant::Ghost)
                        .icon_only()
                        .rounded_full()
                        .leading(Avatar::new("LR").src(SHADCN)).expanded(self.open),
                )
                .align(Align::End)
                // The round trigger's focus ring is round too.
                .trigger_radius(px(16.0))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(MenuItem::new("Account").icon_svg(BADGE_CHECK))
                .item(MenuItem::new("Billing").icon_svg(CREDIT_CARD))
                .item(MenuItem::new("Notifications").icon_svg(BELL))
                .separator()
                .item(MenuItem::new("Sign Out").icon_svg(LOG_OUT)),
        )
    }
}
