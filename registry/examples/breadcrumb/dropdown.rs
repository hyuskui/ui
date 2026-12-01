//! Dropdown
//!
//! `element` takes any element as a crumb. Here a `DropdownMenu` lets people jump to a sibling
//! of the current section.
//! @order 3

use gpui::{div, prelude::*, px, Context, Window};

use crate::icons::{icon, CHEVRON_DOWN};
use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

#[derive(Default)]
pub struct BreadcrumbDropdown {
    open: bool,
}

impl Render for BreadcrumbDropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;

        let trigger = div()
            .id("breadcrumb-dropdown-trigger")
            .flex()
            .items_center()
            .gap_1()
            .cursor_pointer()
            .child("Components")
            .child(icon(CHEVRON_DOWN).size(px(14.0)).text_color(muted));

        let menu = DropdownMenu::new("breadcrumb-dropdown-menu", self.open)
            .trigger(trigger)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Documentation"))
            .item(MenuItem::new("Themes"))
            .item(MenuItem::new("GitHub"));

        Breadcrumb::new("breadcrumb-dropdown")
            .item("Home")
            .element(menu)
            .item("Breadcrumb")
            .separator(move || dot(muted))
    }
}

/// Lucide's dot at 14px: a 2.3px disc in the middle of the icon's box.
fn dot(color: gpui::Hsla) -> impl IntoElement {
    div()
        .flex_none()
        .size(px(14.0))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(14.0 * 4.0 / 24.0)).rounded_full().bg(color))
}
