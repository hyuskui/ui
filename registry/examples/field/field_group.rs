//! Field Group
//!
//! Several `FieldSet`s stacked with a divider, each holding checkboxes with descriptions.
//! @order 9

use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::checkbox::Checkbox;
use crate::ui::field::FieldSet;

pub struct FieldFieldGroup {
    /// Responses push, Tasks push, Tasks email.
    enabled: [bool; 3],
}

impl Default for FieldFieldGroup {
    fn default() -> Self {
        Self { enabled: [true, false, false] }
    }
}

impl FieldFieldGroup {
    fn checkbox(&self, ix: usize, label: &'static str, description: &'static str, cx: &mut Context<Self>) -> Checkbox {
        Checkbox::new(("field-field-group", ix), self.enabled[ix])
            .label(label)
            .description(description)
            .on_toggle(cx.listener(move |this, checked: &bool, _, cx| {
                this.enabled[ix] = *checked;
                cx.notify();
            }))
    }
}

impl Render for FieldFieldGroup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let divider = cx.theme().border;

        div()
            .w(px(400.))
            .flex()
            .flex_col()
            .gap_6()
            .child(
                FieldSet::new()
                    .legend("Responses")
                    .description("Get notified when a long-running request finishes.")
                    .child(self.checkbox(
                        0,
                        "Push notifications",
                        "Receive push notifications on your devices.",
                        cx,
                    )),
            )
            .child(div().h(px(1.)).bg(divider))
            .child(
                FieldSet::new()
                    .legend("Tasks")
                    .description("Get notified when tasks you've created have updates.")
                    .child(self.checkbox(
                        1,
                        "Push notifications",
                        "Receive push notifications on your devices.",
                        cx,
                    ))
                    .child(self.checkbox(
                        2,
                        "Email notifications",
                        "Receive email updates about your tasks.",
                        cx,
                    )),
            )
    }
}
