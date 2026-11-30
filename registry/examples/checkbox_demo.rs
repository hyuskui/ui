use gpui::{prelude::*, Context, Window};

use crate::ui::checkbox::Checkbox;

#[derive(Default)]
pub struct Settings {
    accept_terms: bool,
}

impl Render for Settings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Checkbox::new("terms", self.accept_terms)
            .label("Accept terms and conditions")
            .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                this.accept_terms = *checked;
                cx.notify();
            }))
    }
}
