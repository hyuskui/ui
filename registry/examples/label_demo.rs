use gpui::{div, prelude::*, Context, Window};

use crate::ui::checkbox::Checkbox;
use crate::ui::label::Label;

#[derive(Default)]
pub struct LabelDemo {
    accepted: bool,
}

impl Render for LabelDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                // The whole row is the click target, so clicking the label toggles the box.
                div()
                    .id("terms")
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.accepted = !this.accepted;
                        cx.notify();
                    }))
                    .child(Checkbox::new("terms-box", self.accepted))
                    .child(Label::new("Accept terms and conditions")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Checkbox::new("newsletter-box", false).disabled(true))
                    .child(Label::new("Subscribe to the newsletter").disabled(true)),
            )
    }
}
