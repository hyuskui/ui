//! Checkbox
//!
//! A group of checkboxes edits one `Vec` field: `on_change_with` adds or removes the box's
//! id, and `array().min(...)` requires at least one. Each box gets a focus handle from
//! `focus_handle_at`, so an empty submit focuses the first one.
//! @order 4
//! @height 560

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::checkbox::Checkbox;
use crate::ui::field::{Field, FieldSet};
use crate::ui::form::{array, debug_json, field, Form, FormExt, Schema};
use crate::ui::separator::Separator;
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Debug, PartialEq)]
struct Notifications {
    responses: bool,
    tasks: Vec<String>,
}

const TASKS: [(&str, &str); 2] = [("push", "Push notifications"), ("email", "Email notifications")];

fn notifications_schema() -> Schema<Notifications> {
    Schema::<Notifications>::new().field(
        field!(tasks),
        array().min(1, "Please select at least one notification type."),
    )
}

pub fn form_checkbox(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-checkbox", cx, |_, _| {
        Form::new(Notifications {
            responses: true,
            tasks: Vec::new(),
        })
        .schema(notifications_schema())
        .on_success(|values, _, cx| {
            toast(
                Toast::new("You submitted the following values:").code(debug_json(values)),
                cx,
            )
        })
    });
    // Handles come before `form.read(cx)`, which borrows the form.
    let focus: Vec<_> = (0..TASKS.len())
        .map(|ix| form.focus_handle_at(&field!(tasks), ix, window, cx))
        .collect();
    let f = form.read(cx);
    let invalid = f.invalid("tasks");

    let tasks = TASKS.iter().enumerate().fold(
        div().flex().flex_col().gap_3(),
        |list, (ix, (id, label))| {
            let checked = f.values().tasks.iter().any(|task| task == id);
            list.child(
                Checkbox::new(("form-checkbox-task", ix), checked)
                    .label(*label)
                    .focus_handle(focus[ix].clone())
                    .invalid(invalid)
                    .on_toggle(form.on_change_with(field!(tasks), move |tasks: &mut Vec<String>, on: &bool| {
                        tasks.retain(|task| task != id);
                        if *on {
                            tasks.push(id.to_string());
                        }
                    })),
            )
        },
    );

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Notifications")
                .description("Manage your notification preferences.")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_6()
                        .child(
                            FieldSet::new()
                                .legend("Responses")
                                .label_legend(true)
                                .description(
                                    "Get notified for requests that take time, like research or image generation.",
                                )
                                // Always on in this demo, as in shadcn's.
                                .child(
                                    Checkbox::new("form-checkbox-responses", f.values().responses)
                                        .label("Push notifications")
                                        .disabled(true),
                                ),
                        )
                        .child(Separator::horizontal())
                        .child(
                            FieldSet::new()
                                .legend("Tasks")
                                .label_legend(true)
                                .description("Get notified when tasks you've created have updates.")
                                .child(tasks)
                                .when_some(f.error("tasks"), |set, error| set.child(Field::new().error(error))),
                        ),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-checkbox-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-checkbox-save", "Save").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
