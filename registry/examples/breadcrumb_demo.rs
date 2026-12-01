use gpui::{prelude::*, Context, Window};

use crate::icons::{icon, ELLIPSIS};
use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};

#[derive(Default)]
pub struct BreadcrumbDemo {
    open: bool,
}

impl Render for BreadcrumbDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        // The collapsed levels sit behind a small ghost icon button that opens a menu.
        let trigger = Button::new("breadcrumb-demo-trigger", "")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .icon_only()
            .leading(icon(ELLIPSIS).text_color(muted));
        let menu = DropdownMenu::new("breadcrumb-demo-menu", self.open)
            .trigger(trigger)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .item(MenuItem::new("Documentation"))
            .item(MenuItem::new("Themes"))
            .item(MenuItem::new("GitHub"));

        Breadcrumb::new("breadcrumb-demo")
            .item("Home")
            .element(menu)
            .item("Components")
            .item("Breadcrumb")
    }
}
