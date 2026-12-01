//! Radio
//!
//! `radio` marks the chosen option of each group with a check on the left.
//! @order 2

use gpui::{div, prelude::*, px, ClickEvent, Context, Window};

use crate::ui::dropdown_menu::MenuItem;
use crate::ui::menubar::{Menubar, MenubarMenu};

const USERS: [&str; 3] = ["Andy", "Benoit", "Luis"];
const THEMES: [&str; 3] = ["Light", "Dark", "System"];

pub struct MenubarRadio {
    open: Option<usize>,
    user: usize,
    theme: usize,
}

// Benoit and the system theme start selected, so `Default` is written out instead of derived.
impl Default for MenubarRadio {
    fn default() -> Self {
        Self {
            open: None,
            user: 1,
            theme: 2,
        }
    }
}

impl Render for MenubarRadio {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut profiles = MenubarMenu::new("Profiles");
        for (ix, name) in USERS.into_iter().enumerate() {
            profiles = profiles.item(MenuItem::new(name).radio(self.user == ix).on_select(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.user = ix;
                    cx.notify();
                },
            )));
        }
        let profiles = profiles
            .separator()
            .item(MenuItem::new("Edit...").inset(true))
            .item(MenuItem::new("Add Profile...").inset(true));
        let mut theme = MenubarMenu::new("Theme");
        for (ix, name) in THEMES.into_iter().enumerate() {
            theme = theme.item(MenuItem::new(name).radio(self.theme == ix).on_select(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.theme = ix;
                    cx.notify();
                },
            )));
        }
        div().h(px(200.0)).w(px(320.0)).child(
            Menubar::new("menubar-radio", self.open)
            .width(px(288.0))
            .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                this.open = *open;
                cx.notify();
            }))
                .menu(profiles)
                .menu(theme),
        )
    }
}
