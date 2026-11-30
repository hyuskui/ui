//! Form State
//!
//! Everything react-hook-form's `formState` holds, live: dirty and touched fields, validity,
//! submit state. `watch_all` reports each change as it happens, `load_values` fills the form
//! from a (simulated) request, and the reset buttons show `reset_with`'s keep-options.
//! @order 13
//! @height 600

use std::time::Duration;

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::form::{field, string, Form, FormExt, Mode, ResetOptions, Schema};
use crate::ui::switch::Switch;

#[derive(Clone, Default, Debug, PartialEq)]
struct Account {
    email: String,
    username: String,
}

const MONO: &str = "Geist Mono";

fn account_schema() -> Schema<Account> {
    Schema::<Account>::new()
        .field(field!(email), string().email("Enter a valid email address."))
        .field(field!(username), string().min(3, "Username must be at least 3 characters."))
}

pub fn form_state(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-state", cx, |_, _| {
        Form::new(Account::default()).schema(account_schema()).mode(Mode::OnTouched)
    });
    // `watch_all` calls back on every change; the subscription lives as long as this state.
    let last_change = window.use_keyed_state("form-state-last-change", cx, |_, _| None::<SharedString>);
    window.use_keyed_state("form-state-watch", cx, |_, cx| {
        let last_change = last_change.clone();
        form.watch_all(cx, move |_, name, cx| {
            let name = name.cloned().unwrap_or_else(|| "(reset)".into());
            last_change.update(cx, |last, cx| {
                *last = Some(name);
                cx.notify();
            })
        })
    });
    let email = form.input(field!(email), window, cx, |input| input.placeholder("m@example.com"));
    let username = form.input(field!(username), window, cx, |input| input.placeholder("shadcn"));
    let theme = cx.theme();
    let (muted, foreground, border) = (theme.muted_foreground, theme.foreground, theme.border);
    let f = form.read(cx);

    let list = |names: Vec<SharedString>| -> String {
        let quoted: Vec<String> = names.iter().map(|name| format!("{name:?}")).collect();
        format!("[{}]", quoted.join(", "))
    };
    let rows: Vec<(&str, String)> = vec![
        ("isDirty", f.is_dirty().to_string()),
        ("dirtyFields", list(f.dirty_fields())),
        ("touchedFields", list(f.touched_fields())),
        ("isValid", f.is_valid().to_string()),
        ("isValidating", f.is_validating().to_string()),
        ("isSubmitted", f.is_submitted().to_string()),
        ("isSubmitSuccessful", f.is_submit_successful().to_string()),
        ("submitCount", f.submit_count().to_string()),
        ("isLoading", f.is_loading().to_string()),
        ("disabled", f.is_disabled().to_string()),
        ("watch(email)", format!("{:?}", f.values().email)),
        (
            "last change",
            last_change.read(cx).clone().map_or("none".into(), |name| name.to_string()),
        ),
    ];
    let inspector = rows.into_iter().fold(
        div().flex().flex_col().gap_1().font_family(MONO).text_xs(),
        |panel, (name, value)| {
            panel.child(
                div()
                    .flex()
                    .justify_between()
                    .gap_4()
                    .child(div().text_color(muted).child(name))
                    .child(div().text_color(foreground).truncate().child(value)),
            )
        },
    );

    let actions = {
        let (load, keep_values, keep_errors, disable) =
            (form.downgrade(), form.downgrade(), form.downgrade(), form.downgrade());
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(
                Button::new("form-state-load", "Load profile")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .disabled(f.is_loading())
                    .on_click(move |_, window, cx| {
                        load.update(cx, |form, cx| {
                            // Stands in for a request: answers after a second.
                            form.load_values(
                                |cx| async move {
                                    cx.background_executor().timer(Duration::from_millis(1000)).await;
                                    Account {
                                        email: "ada@example.com".into(),
                                        username: "ada".into(),
                                    }
                                },
                                window,
                                cx,
                            )
                        })
                        .ok();
                    }),
            )
            .child(
                Button::new("form-state-reset", "Reset")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(form.handle_reset()),
            )
            .child(
                Button::new("form-state-keep-values", "Reset, keep values")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_, window, cx| {
                        let options = ResetOptions {
                            keep_values: true,
                            ..ResetOptions::default()
                        };
                        keep_values.update(cx, |form, cx| form.reset_with(None, options, window, cx)).ok();
                    }),
            )
            .child(
                Button::new("form-state-keep-errors", "Reset, keep errors")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_, window, cx| {
                        let options = ResetOptions {
                            keep_errors: true,
                            ..ResetOptions::default()
                        };
                        keep_errors.update(cx, |form, cx| form.reset_with(None, options, window, cx)).ok();
                    }),
            )
            .child(
                Switch::new("form-state-disabled", f.is_disabled())
                    .label("Disable form")
                    .size(crate::ui::switch::SwitchSize::Sm)
                    .on_toggle(move |on, _, cx| {
                        disable.update(cx, |form, cx| form.set_disabled(*on, cx)).ok();
                    }),
            )
    };

    div()
        .w(px(672.))
        .flex()
        .gap_4()
        .items_start()
        .child(
            div().w(px(320.)).flex_none().child(
                Card::new()
                    .title("Account")
                    .description("Edit, blur and submit to watch the state change.")
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_5()
                            .child(f.field("email").label("Email").disabled(f.is_disabled()).child(email))
                            .child(f.field("username").label("Username").disabled(f.is_disabled()).child(username)),
                    )
                    .footer(
                        Button::new("form-state-save", "Save")
                            .disabled(f.is_disabled())
                            .on_click(form.handle_submit()),
                    ),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(border)
                .child(div().text_sm().font_weight(gpui::FontWeight::MEDIUM).child("formState"))
                .child(inspector)
                .child(actions),
        )
}
