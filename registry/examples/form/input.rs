//! Input
//!
//! Bind a `TextInput` to a `String` field with `form.input(...)`. The form owns the input,
//! keeps its text in sync on reset, and marks it invalid when the field has an error.
//! @order 1
//! @height 420

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::form::{debug_json, field, string, Form, FormExt, Schema};
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Default, Debug, PartialEq)]
struct Profile {
    username: String,
}

fn profile_schema() -> Schema<Profile> {
    Schema::<Profile>::new().field(
        field!(username),
        string()
            .min(3, "Username must be at least 3 characters.")
            .max(10, "Username must be at most 10 characters.")
            .refine(
                |name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                "Username can only contain letters, numbers, and underscores.",
            ),
    )
}

pub fn form_input(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-input", cx, |_, _| {
        Form::new(Profile::default()).schema(profile_schema()).on_success(|values, _, cx| {
            toast(
                Toast::new("You submitted the following values:").code(debug_json(values)),
                cx,
            )
        })
    });
    let username = form.input(field!(username), window, cx, |input| input.placeholder("shadcn"));
    let f = form.read(cx);

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Profile Settings")
                .description("Update your profile information below.")
                .child(
                    f.field("username")
                        .label("Username")
                        .description(
                            "This is your public display name. Must be between 3 and 10 characters. \
                             Must only contain letters, numbers, and underscores.",
                        )
                        .child(username),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-input-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-input-save", "Save").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
