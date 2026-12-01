//! Responsive
//!
//! Show a `Dialog` in wide windows and a `Drawer` in narrow ones by checking the viewport width
//! when rendering. Resize the window to switch between them.
//! @order 6
//! @height 288

use gpui::{div, prelude::*, px, Context, Focusable, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::{Dialog, DialogStyle};
use crate::ui::drawer::{Drawer, DrawerStyle};
use crate::ui::input::{InputStyle, TextInput};
use crate::ui::label::Label;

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
        let email = window.use_keyed_state("drawer-responsive-email", cx, |_, cx| {
            TextInput::new(cx).default_value("shadcn@example.com").style(InputStyle::Rhea)
        });
        let username = window.use_keyed_state("drawer-responsive-username", cx, |_, cx| {
            TextInput::new(cx).default_value("@shadcn").style(InputStyle::Rhea)
        });
        let first = email.read(cx).focus_handle(cx);
        let field = |label: &'static str, input| div().flex().flex_col().gap_3().child(Label::new(label)).child(input);
        let save = Button::new("drawer-responsive-save", "Save changes").padding_x(px(12.0)).on_click(cx.listener(|this, _, _, cx| {
            this.open = false;
            cx.notify();
        }));
        let form = div()
            .flex()
            .flex_col()
            .gap_6()
            .child(field("Email", email))
            .child(field("Username", username))
            .child(save);
        let trigger = Button::new("drawer-responsive-trigger", "Edit Profile").variant(ButtonVariant::Outline);
        let on_open_change = cx.listener(|this, open: &bool, _, cx| {
            this.open = *open;
            cx.notify();
        });

        if window.viewport_size().width >= px(DESKTOP_WIDTH) {
            Dialog::new("drawer-responsive-dialog", self.open)
                .style(DialogStyle::Rhea)
                .initial_focus(first)
                .trigger(trigger)
                .width(px(425.0))
                .title(TITLE)
                .description(DESCRIPTION)
                .on_open_change(on_open_change)
                .child(form)
                .into_any_element()
        } else {
            Drawer::new("drawer-responsive-drawer", self.open)
                .style(DrawerStyle::Rhea)
                .initial_focus(first)
                .trigger(trigger)
                .title(TITLE)
                .description(DESCRIPTION)
                .on_open_change(on_open_change)
                .child(form)
                .into_any_element()
        }
    }
}
