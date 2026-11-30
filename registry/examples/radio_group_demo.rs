use gpui::{div, prelude::*, Context, FontWeight, Window};

use crate::ui::radio_group::RadioGroup;

#[derive(Default)]
pub struct NotificationSettings {
    notify_about: Option<usize>,
}

impl Render for NotificationSettings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child("Notify me about"))
            .child(
                RadioGroup::new("notify", self.notify_about)
                    .option("All new messages")
                    .option("Direct messages and mentions")
                    .option("Nothing")
                    .disabled_option("Only from my manager")
                    .on_change(cx.listener(|this, ix: &usize, _, cx| {
                        this.notify_about = Some(*ix);
                        cx.notify();
                    })),
            )
    }
}
