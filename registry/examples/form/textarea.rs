//! Textarea
//!
//! A multi-line `TextInput` binds the same way; Enter adds a newline instead of submitting.
//! @order 2
//! @height 500

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::form::{debug_json, field, string, Form, FormExt, Schema};
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Default, Debug, PartialEq)]
struct Personalization {
    about: String,
}

fn personalization_schema() -> Schema<Personalization> {
    Schema::<Personalization>::new().field(
        field!(about),
        string()
            .min(10, "Please provide at least 10 characters.")
            .max(200, "Please keep it under 200 characters."),
    )
}

pub fn form_textarea(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-textarea", cx, |_, _| {
        Form::new(Personalization::default())
            .schema(personalization_schema())
            .on_success(|values, _, cx| {
                toast(
                    Toast::new("You submitted the following values:").code(debug_json(values)),
                    cx,
                )
            })
    });
    let about = form.input(field!(about), window, cx, |input| {
        input.multi_line(5).placeholder("I'm a software engineer...")
    });
    let f = form.read(cx);

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Personalization")
                .description("Customize your experience by telling us more about yourself.")
                .child(
                    f.field("about")
                        .label("More about you")
                        .description(
                            "Tell us more about yourself. This will be used to help us personalize your experience.",
                        )
                        .child(about),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-textarea-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-textarea-save", "Save").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
