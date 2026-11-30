//! Complex Forms
//!
//! Radio cards, a select, a checkbox list and a switch in one form, validated by one schema.
//! Every control has a focus handle from the form, so Tab walks them in order and an empty
//! submit focuses the first invalid one, whatever kind of control it is.
//! @order 7
//! @height 1080

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::checkbox::Checkbox;
use crate::ui::field::{Field, FieldSet};
use crate::ui::form::{array, debug_json, field, string, Form, FormExt, Schema};
use crate::ui::radio_group::RadioGroup;
use crate::ui::select::{Select, SelectOption};
use crate::ui::separator::Separator;
use crate::ui::switch::Switch;
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Debug, PartialEq)]
struct Preferences {
    plan: String,
    billing_period: String,
    addons: Vec<String>,
    email_notifications: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            plan: "basic".into(),
            billing_period: String::new(),
            addons: Vec::new(),
            email_notifications: false,
        }
    }
}

const PLANS: [(&str, &str, &str); 2] = [
    ("basic", "Basic", "For individuals and small teams"),
    ("pro", "Pro", "For businesses with higher demands"),
];

const ADDONS: [(&str, &str, &str); 3] = [
    ("analytics", "Analytics", "Advanced analytics and reporting"),
    ("backup", "Backup", "Automated daily backups"),
    ("support", "Priority Support", "24/7 premium customer support"),
];

fn preferences_schema() -> Schema<Preferences> {
    Schema::<Preferences>::new()
        .field(
            field!(plan),
            string().min(1, "Please select a subscription plan.").refine(
                |plan| plan == "basic" || plan == "pro",
                "Invalid plan selection. Please choose Basic or Pro.",
            ),
        )
        .field(field!(billing_period), string().min(1, "Please select a billing period."))
        .field(
            field!(addons),
            array()
                .min(1, "Please select at least one add-on")
                .max(3, "You can select up to 3 add-ons"),
        )
}

pub fn form_complex(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-complex", cx, |_, _| {
        Form::new(Preferences::default())
            .schema(preferences_schema())
            .on_success(|values, _, cx| {
                toast(
                    Toast::new("You submitted the following values:").code(debug_json(values)),
                    cx,
                )
            })
    });
    let billing_open = window.use_keyed_state("form-complex-billing-open", cx, |_, _| false);
    let plan_focus = form.focus_handle(&field!(plan), window, cx);
    let billing_focus = form.focus_handle(&field!(billing_period), window, cx);
    let addon_focus: Vec<_> = (0..ADDONS.len())
        .map(|ix| form.focus_handle_at(&field!(addons), ix, window, cx))
        .collect();
    let email_focus = form.focus_handle(&field!(email_notifications), window, cx);
    let f = form.read(cx);
    let values = f.values();

    let plan = PLANS
        .iter()
        .fold(
            RadioGroup::new(
                "form-complex-plan",
                PLANS.iter().position(|(id, _, _)| *id == values.plan),
            )
            .cards(true)
            .focus_handle(plan_focus)
            .invalid(f.invalid("plan")),
            |group, (_, title, description)| group.option_with_description(*title, *description),
        )
        .on_change(form.on_change_with(field!(plan), |plan: &mut String, ix: &usize| {
            if let Some((id, _, _)) = PLANS.get(*ix) {
                *plan = id.to_string();
            }
        }));

    let billing = Select::new(
        "form-complex-billing",
        (!values.billing_period.is_empty()).then(|| SharedString::from(values.billing_period.clone())),
        *billing_open.read(cx),
    )
    .placeholder("Select")
    .width(px(398.))
    .focus_handle(billing_focus)
    .invalid(f.invalid("billing_period"))
    .option(SelectOption::new("monthly", "Monthly"))
    .option(SelectOption::new("yearly", "Yearly"))
    .on_open_change(move |next, _, cx| {
        billing_open.update(cx, |open, cx| {
            *open = *next;
            cx.notify();
        })
    })
    .on_change(form.on_change_with(
        field!(billing_period),
        |period: &mut String, value: &SharedString| *period = value.to_string(),
    ));

    let addons_invalid = f.invalid("addons");
    let addons = ADDONS.iter().enumerate().fold(
        div().flex().flex_col().gap_4(),
        |list, (ix, (id, title, description))| {
            let checked = values.addons.iter().any(|addon| addon == id);
            list.child(
                Checkbox::new(("form-complex-addon", ix), checked)
                    .label(*title)
                    .description(*description)
                    .focus_handle(addon_focus[ix].clone())
                    .invalid(addons_invalid)
                    .on_toggle(form.on_change_with(field!(addons), move |addons: &mut Vec<String>, on: &bool| {
                        addons.retain(|addon| addon != id);
                        if *on {
                            addons.push(id.to_string());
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
                .title("You're almost there!")
                .description("Choose your subscription plan and billing period.")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_6()
                        .child(
                            FieldSet::new()
                                .legend("Subscription Plan")
                                .description("Choose your subscription plan.")
                                .child(plan)
                                .when_some(f.error("plan"), |set, error| set.child(Field::new().error(error))),
                        )
                        .child(Separator::horizontal())
                        .child(
                            f.field("billing_period")
                                .label("Billing Period")
                                .description("Choose how often you want to be billed.")
                                .child(billing),
                        )
                        .child(Separator::horizontal())
                        .child(
                            FieldSet::new()
                                .legend("Add-ons")
                                .description("Select additional features you'd like to include.")
                                .child(addons)
                                .when_some(f.error("addons"), |set, error| set.child(Field::new().error(error))),
                        )
                        .child(Separator::horizontal())
                        .child(
                            Field::new()
                                .horizontal(true)
                                .label("Email Notifications")
                                .description("Receive email updates about your subscription")
                                .child(
                                    Switch::new("form-complex-email", values.email_notifications)
                                        .focus_handle(email_focus)
                                        .on_toggle(form.on_change(field!(email_notifications))),
                                ),
                        ),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(Button::new("form-complex-save", "Save Preferences").on_click(form.handle_submit()))
                        .child(
                            Button::new("form-complex-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        ),
                ),
        )
        .child(Toaster::new())
}
