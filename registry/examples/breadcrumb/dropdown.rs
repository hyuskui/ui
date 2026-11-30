//! Dropdown
//!
//! `element` takes any element as a crumb. Here a `DropdownMenu` lets people jump to a sibling
//! of the current section.
//! @order 3

use gpui::{div, prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

// Lucide's chevron-down. GPUI paints SVGs as a mask tinted with the text color.
const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;

#[derive(Default)]
pub struct BreadcrumbDropdown {
    open: bool,
}

impl Render for BreadcrumbDropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, muted) = (theme.foreground, theme.muted_foreground);

        let trigger = div()
            .id("breadcrumb-dropdown-trigger")
            .flex()
            .items_center()
            .gap_1()
            .cursor_pointer()
            .hover(move |style| style.text_color(fg))
            .child("Components")
            .child(svg().data(CHEVRON_DOWN).size(px(14.0)).text_color(muted));

        let menu = DropdownMenu::new("breadcrumb-dropdown-menu", self.open)
            .trigger(trigger)
            .width(px(160.0))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Documentation"))
            .item(MenuItem::new("Themes"))
            .item(MenuItem::new("GitHub"));

        // Top-aligned so the menu has room to open downward in the preview.
        div().h(px(200.0)).child(
            Breadcrumb::new("breadcrumb-dropdown")
                .item("Home")
                .element(menu)
                .item("Breadcrumb"),
        )
    }
}
