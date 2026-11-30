//! Radio Group
//!
//! The field stores the plan id; `on_change_with` maps the picked option's index to it. The
//! group's focus handle comes from the form, so an empty submit focuses it.
//! @order 5
//! @height 600

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::field::{Field, FieldSet};
use crate::ui::form::{debug_json, field, string, Form, FormExt, Schema};
use crate::ui::radio_group::RadioGroup;
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Default, Debug, PartialEq)]
struct Subscription {
    plan: String,
}

const PLANS: [(&str, &str, &str); 3] = [
    ("starter", "Starter (100K tokens/month)", "For everyday use with basic features."),
    ("pro", "Pro (1M tokens/month)", "For advanced AI usage with more features."),
    ("enterprise", "Enterprise (Unlimited tokens)", "For large teams and heavy usage."),
];

fn subscription_schema() -> Schema<Subscription> {
    Schema::<Subscription>::new().field(
        field!(plan),
        string().min(1, "You must select a subscription plan to continue."),
    )
}

pub fn form_radio_group(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-radio-group", cx, |_, _| {
        Form::new(Subscription::default())
            .schema(subscription_schema())
            .on_success(|values, _, cx| {
                toast(
                    Toast::new("You submitted the following values:").code(debug_json(values)),
                    cx,
                )
            })
    });
    let focus = form.focus_handle(&field!(plan), window, cx);
    let f = form.read(cx);
    let selected = PLANS.iter().position(|(id, _, _)| *id == f.values().plan);

    let plans = PLANS.iter().fold(
        RadioGroup::new("form-radio-group-plan", selected)
            .cards(true)
            .focus_handle(focus)
            .invalid(f.invalid("plan")),
        |group, (_, title, description)| group.option_with_description(*title, *description),
    );
    let plans = plans.on_change(form.on_change_with(field!(plan), |plan: &mut String, ix: &usize| {
        if let Some((id, _, _)) = PLANS.get(*ix) {
            *plan = id.to_string();
        }
    }));

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Subscription Plan")
                .description("See pricing and features for each plan.")
                .child(
                    FieldSet::new()
                        .legend("Plan")
                        .description("You can upgrade or downgrade your plan at any time.")
                        .child(plans)
                        .when_some(f.error("plan"), |set, error| set.child(Field::new().error(error))),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-radio-group-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-radio-group-save", "Save").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
