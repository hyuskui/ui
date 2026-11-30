//! Checkboxes Icons
//!
//! Checkbox items take an `icon` too, so each notification channel shows what it is.
//! @order 6

use gpui::{div, prelude::*, px, svg, ClickEvent, Context, Hsla, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

const MAIL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="16" x="2" y="4" rx="2"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/></svg>"#;
const MESSAGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>"#;
const BELL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/></svg>"#;

const CHANNELS: [(&str, &[u8]); 3] = [("Email", MAIL), ("SMS", MESSAGE), ("Push", BELL)];

pub struct DropdownMenuCheckboxesIcons {
    open: bool,
    enabled: [bool; 3],
}

// Email starts on, so `Default` is written out instead of derived.
impl Default for DropdownMenuCheckboxesIcons {
    fn default() -> Self {
        Self {
            open: false,
            enabled: [true, false, true],
        }
    }
}

impl Render for DropdownMenuCheckboxesIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        let menu = DropdownMenu::new("dropdown-menu-checkboxes-icons", self.open)
            .trigger(
                Button::new("dropdown-menu-checkboxes-icons-trigger", "Notifications")
                    .variant(ButtonVariant::Outline),
            )
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .label("Notify me by")
            .separator();
        let menu = CHANNELS.iter().enumerate().fold(menu, |menu, (ix, &(name, data))| {
            menu.item(
                MenuItem::new(name)
                    .icon(icon(data, fg))
                    .checked(self.enabled[ix])
                    .on_select(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.enabled[ix] = !this.enabled[ix];
                        cx.notify();
                    })),
            )
        });
        div().h(px(220.0)).w(px(224.0)).child(menu)
    }
}

fn icon(data: &'static [u8], color: Hsla) -> impl IntoElement {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
