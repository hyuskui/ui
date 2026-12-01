//! Checkbox
//!
//! `checked` turns an item into a checkbox, marked on the left. `inset` lines plain items up
//! with them.
//! @order 1

use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use crate::ui::dropdown_menu::MenuItem;
use crate::ui::menubar::{Menubar, MenubarMenu};

const FORMATS: [&str; 3] = ["Strikethrough", "Code", "Superscript"];

pub struct MenubarCheckbox {
    open: Option<usize>,
    bookmarks: bool,
    full_urls: bool,
    formats: [bool; 3],
}

// Full URLs and strikethrough start checked, so `Default` is written out instead of derived.
impl Default for MenubarCheckbox {
    fn default() -> Self {
        Self {
            open: None,
            bookmarks: false,
            full_urls: true,
            formats: [true, false, false],
        }
    }
}

impl Render for MenubarCheckbox {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut format = MenubarMenu::new("Format");
        for (ix, name) in FORMATS.into_iter().enumerate() {
            format = format.item(MenuItem::new(name).checked(self.formats[ix]).on_select(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.formats[ix] = !this.formats[ix];
                    cx.notify();
                },
            )));
        }
        div().h(px(180.0)).w(px(320.0)).child(
            Menubar::new("menubar-checkbox", self.open)
            .width(px(288.0))
            .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                this.open = *open;
                cx.notify();
            }))
                .menu(
                    MenubarMenu::new("View")
                        .width(px(256.0))
                        .item(MenuItem::new("Always Show Bookmarks Bar").checked(self.bookmarks).on_select(
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.bookmarks = !this.bookmarks;
                                cx.notify();
                            }),
                        ))
                        .item(MenuItem::new("Always Show Full URLs").checked(self.full_urls).on_select(
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.full_urls = !this.full_urls;
                                cx.notify();
                            }),
                        ))
                        .separator()
                        .item(MenuItem::new("Reload").inset(true).shortcut("⌘R"))
                        .item(MenuItem::new("Force Reload").inset(true).shortcut("⇧⌘R").disabled(true)),
                )
                .menu(format),
        )
    }
}
