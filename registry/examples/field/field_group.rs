//! Field Group
//!
//! Several `FieldSet`s stacked with a divider, each holding a group of checkboxes.
//! @order 10

use gpui::{div, prelude::*, px, App, Context, Div, FontWeight, Window};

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
    fn checkbox(&self, ix: usize, label: &'static str, cx: &mut Context<Self>) -> Checkbox {
        Checkbox::new(("field-field-group", ix), self.enabled[ix])
            .label(label)
            .label_weight(FontWeight::NORMAL)
            // The first one is on and locked, like `defaultChecked disabled`.
            .disabled(ix == 0)
            .on_toggle(cx.listener(move |this, checked: &bool, _, cx| {
                this.enabled[ix] = *checked;
                cx.notify();
            }))
    }
}

fn label(text: &'static str, cx: &App) -> Div {
    div()
        .text_sm()
        .line_height(px(19.25))
        .font_weight(FontWeight::MEDIUM)
        .text_color(cx.theme().foreground)
        .child(text)
}

fn description(text: &'static str, cx: &App) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap_x_1()
        .text_sm()
        .line_height(px(21.))
        .text_color(cx.theme().muted_foreground)
        .child(text)
}

impl Render for FieldFieldGroup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let divider = cx.theme().border;

        // `FieldGroup` (20px apart) with a `FieldSeparator`: a hairline in a 20px row pulled
        // 8px closer on each side. Each checkbox group is `gap-3`.
        div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_5()
            .child(
                // A `FieldLabel` and a `FieldDescription` as plain children of the set, so the set's
                // 16px gap separates them too.
                FieldSet::new()
                    .child(label("Responses", cx))
                    .child(description(
                        "Get notified when ChatGPT responds to requests that take time, like research or \
                         image generation.",
                        cx,
                    ))
                    .child(self.checkbox(0, "Push notifications", cx)),
            )
            .child(div().my(px(-8.)).h(px(20.)).flex().items_center().child(div().w_full().h(px(1.)).bg(divider)))
            .child(
                FieldSet::new()
                    .child(label("Tasks", cx))
                    .child(
                        description("Get notified when tasks you've created have updates.", cx)
                            .child(div().underline().child("Manage tasks")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(self.checkbox(1, "Push notifications", cx))
                            .child(self.checkbox(2, "Email notifications", cx)),
                    ),
            )
    }
}
