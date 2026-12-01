//! With Icons
//!
//! `icon` puts an icon before an item's label.
//! @order 4

use gpui::{div, prelude::*, px, Context, Window};

use crate::icons::{CIRCLE_HELP, FILE, FOLDER, SAVE, SETTINGS, TRASH};
use crate::ui::dropdown_menu::MenuItem;
use crate::ui::menubar::{Menubar, MenubarMenu};

#[derive(Default)]
pub struct MenubarIcons {
    open: Option<usize>,
}

impl Render for MenubarIcons {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().h(px(180.0)).w(px(320.0)).child(
            Menubar::new("menubar-icons", self.open)
            .width(px(288.0))
            .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                this.open = *open;
                cx.notify();
            }))
                .menu(
                    MenubarMenu::new("File")
                        .item(MenuItem::new("New File").icon_svg(FILE).shortcut("⌘N"))
                        .item(MenuItem::new("Open Folder").icon_svg(FOLDER))
                        .separator()
                        .item(MenuItem::new("Save").icon_svg(SAVE).shortcut("⌘S")),
                )
                .menu(
                    MenubarMenu::new("More")
                        .item(MenuItem::new("Settings").icon_svg(SETTINGS))
                        .item(MenuItem::new("Help").icon_svg(CIRCLE_HELP))
                        .separator()
                        .item(MenuItem::new("Delete").icon_svg(TRASH).destructive(true)),
                ),
        )
    }
}
