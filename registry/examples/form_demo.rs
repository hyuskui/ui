use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::form::{debug_json, field, string, Form, FormExt, Schema};
use crate::ui::input_group::InputGroup;
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Default, Debug, PartialEq)]
struct BugReport {
    title: String,
    description: String,
}

fn bug_report_schema() -> Schema<BugReport> {
    Schema::<BugReport>::new()
        .field(
            field!(title),
            string()
                .min(5, "Bug title must be at least 5 characters.")
                .max(32, "Bug title must be at most 32 characters."),
        )
        .field(
            field!(description),
            string()
                .min(20, "Description must be at least 20 characters.")
                .max(100, "Description must be at most 100 characters."),
        )
}

pub fn form_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-demo", cx, |_, _| {
        Form::new(BugReport::default())
            .schema(bug_report_schema())
            .on_success(|values, _, cx| {
                toast(
                    Toast::new("You submitted the following values:").code(debug_json(values)),
                    cx,
                )
            })
    });
    let title = form.input(field!(title), window, cx, |input| {
        input.placeholder("Login button not working on mobile")
    });
    let description = form.input(field!(description), window, cx, |input| {
        input
            .multi_line(4)
            .bare()
            .placeholder("I'm having an issue with the login button on mobile.")
    });

    let f = form.read(cx);
    let count = f.values().description.chars().count();

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Bug Report")
                .description("Help us improve by reporting bugs you encounter.")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_6()
                        .child(f.field("title").label("Bug Title").child(title))
                        .child(
                            f.field("description")
                                .label("Description")
                                .description("Include steps to reproduce, expected behavior, and what actually happened.")
                                .child(InputGroup::new(description).block_end(format!("{count}/100 characters"))),
                        ),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-demo-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-demo-submit", "Submit").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
