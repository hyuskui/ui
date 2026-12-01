//! Validation Modes
//!
//! Pick a mode, then type in a field and tab away to see when its error appears. Opening the
//! plan's list doesn't count as leaving it; leaving the field does. After the first submit
//! every mode revalidates on change.
//! @order 10
//! @height 620

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::form::{field, string, Form, FormExt, Mode, Schema};
use crate::ui::select::{Select, SelectOption};
use crate::ui::tabs::Tabs;

#[derive(Clone, Default, Debug, PartialEq)]
struct Account {
    email: String,
    username: String,
    plan: String,
}

const PLANS: [(&str, &str); 3] = [("hobby", "Hobby"), ("pro", "Pro"), ("team", "Team")];

const MODES: [(Mode, &str, &str); 5] = [
    (Mode::OnSubmit, "OnSubmit", "Validation triggers on submit (default)."),
    (Mode::OnBlur, "OnBlur", "Validation triggers on blur."),
    (Mode::OnChange, "OnChange", "Validation triggers on every change."),
    (Mode::OnTouched, "OnTouched", "Validation triggers on first blur, then on every change."),
    (Mode::All, "All", "Validation triggers on blur and change."),
];

fn account_schema() -> Schema<Account> {
    Schema::<Account>::new()
        .field(field!(email), string().email("Enter a valid email address."))
        .field(
            field!(username),
            string()
                .min(3, "Username must be at least 3 characters.")
                .max(10, "Username must be at most 10 characters."),
        )
        .field(field!(plan), string().min(1, "Pick a plan."))
}

pub fn form_modes(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-modes", cx, |_, _| {
        Form::new(Account::default()).schema(account_schema())
    });
    let email = form.input(field!(email), window, cx, |input| input.placeholder("name@example.com"));
    let username = form.input(field!(username), window, cx, |input| input.placeholder("shadcn"));
    let plan_focus = form.focus_handle(&field!(plan), window, cx);
    let plan_open = window.use_keyed_state("form-modes-plan-open", cx, |_, _| false);
    let f = form.read(cx);
    let selected = MODES.iter().position(|(mode, _, _)| *mode == f.current_mode()).unwrap_or(0);
    let muted = cx.theme().muted_foreground;
    let touched = f.touched_fields();
    let status = format!(
        "Submitted {} times. Touched: {}.",
        f.submit_count(),
        if touched.is_empty() { "none".to_string() } else { touched.join(", ") }
    );
    let plan = &f.values().plan;
    let plan = PLANS
        .iter()
        .fold(
            Select::new(
                "form-modes-plan",
                (!plan.is_empty()).then(|| SharedString::from(plan.clone())),
                *plan_open.read(cx),
            )
            .placeholder("Select a plan")
            .width(px(448.))
            .focus_handle(plan_focus)
            .invalid(f.invalid("plan")),
            |select, (value, label)| select.option(SelectOption::new(*value, *label)),
        )
        .on_open_change(move |next, _, cx| {
            plan_open.update(cx, |open, cx| {
                *open = *next;
                cx.notify();
            })
        })
        .on_change(form.on_change_with(field!(plan), |plan: &mut String, value: &SharedString| {
            *plan = value.to_string()
        }));
    let switch_mode = form.downgrade();

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .gap_6()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    MODES
                        .iter()
                        .fold(Tabs::new("form-modes-tabs", selected), |tabs, (_, label, _)| tabs.tab(*label))
                        .on_select(move |ix, _, cx| {
                            if let Some((mode, _, _)) = MODES.get(*ix) {
                                switch_mode.update(cx, |form, cx| form.set_mode(*mode, cx)).ok();
                            }
                        }),
                )
                .child(div().text_sm().text_color(muted).child(MODES[selected].2)),
        )
        .child(f.field("email").label("Email").child(email))
        .child(f.field("username").label("Username").child(username))
        .child(f.field("plan").label("Plan").child(plan))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    Button::new("form-modes-reset", "Reset")
                        .variant(ButtonVariant::Outline)
                        .on_click(form.handle_reset()),
                )
                .child(Button::new("form-modes-submit", "Submit").on_click(form.handle_submit()))
                .child(div().ml_2().text_sm().text_color(muted).child(status)),
        )
}
