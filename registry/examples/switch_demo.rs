use gpui::{prelude::*, Context, Window};

use crate::ui::switch::Switch;

#[derive(Default)]
pub struct Preferences {
    airplane_mode: bool,
}

impl Render for Preferences {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Switch::new("airplane", self.airplane_mode)
            .label("Airplane Mode")
            .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                this.airplane_mode = *on;
                cx.notify();
            }))
    }
}
