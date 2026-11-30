//! Responsive
//!
//! Show a `Dialog` in wide windows and a `Drawer` in narrow ones by checking the viewport width
//! when rendering. Resize the window to switch between them.
//! @order 4

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::Dialog;
use crate::ui::drawer::Drawer;
use crate::ui::field::Field;
use crate::ui::input::TextInput;

/// Tailwind's `md` breakpoint, which shadcn's example switches on.
const DESKTOP_WIDTH: f32 = 768.0;
const TITLE: &str = "Edit profile";
const DESCRIPTION: &str = "Make changes to your profile here. Click save when you're done.";

#[derive(Default)]
pub struct DrawerResponsive {
    open: bool,
}

impl Render for DrawerResponsive {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = window.use_keyed_state("drawer-responsive-name", cx, |_, cx| {
            TextInput::new(cx).default_value("Pedro Duarte")
        });
        let username = window.use_keyed_state("drawer-responsive-username", cx, |_, cx| {
            TextInput::new(cx).default_value("@peduarte")
        });

        let form = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Field::new().label("Name").child(name))
            .child(Field::new().label("Username").child(username));
        let trigger = Button::new("drawer-responsive-trigger", "Edit Profile").variant(ButtonVariant::Outline);
        let save = Button::new("drawer-responsive-save", "Save changes").on_click(cx.listener(|this, _, _, cx| {
            this.open = false;
            cx.notify();
        }));
        let on_open_change = cx.listener(|this, open: &bool, _, cx| {
            this.open = *open;
            cx.notify();
        });

        if window.viewport_size().width >= px(DESKTOP_WIDTH) {
            Dialog::new("drawer-responsive-dialog", self.open)
                .trigger(trigger)
                .title(TITLE)
                .description(DESCRIPTION)
                .on_open_change(on_open_change)
                .child(form)
                .footer(save)
                .into_any_element()
        } else {
            Drawer::new("drawer-responsive-drawer", self.open)
                .trigger(trigger)
                .title(TITLE)
                .description(DESCRIPTION)
                .on_open_change(on_open_change)
                .child(form)
                .footer(save)
                .into_any_element()
        }
    }
}
