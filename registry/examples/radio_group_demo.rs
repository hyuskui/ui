use gpui::{prelude::*, Context, Window};

use crate::ui::radio_group::RadioGroup;

pub struct NotificationSettings {
    density: Option<usize>,
}

// Starts on "Comfortable", so `Default` is written out instead of derived.
impl Default for NotificationSettings {
    fn default() -> Self {
        Self { density: Some(1) }
    }
}

impl Render for NotificationSettings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        RadioGroup::new("density", self.density)
            .plain_labels(true)
            .option("Default")
            .option("Comfortable")
            .option("Compact")
            .on_change(cx.listener(|this, ix: &usize, _, cx| {
                this.density = Some(*ix);
                cx.notify();
            }))
    }
}
