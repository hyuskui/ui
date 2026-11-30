//! Async Validation
//!
//! `field_async` checks a username with a (simulated) server once its other rules pass; each
//! keystroke cancels the check before it. `get_field_state` shows it running. The password uses
//! `CriteriaMode::All`, so every rule it fails is listed. Try `admin`, `shadcn` or `hyuskui`.
//! @order 12
//! @height 600

use std::time::Duration;

use gpui::{div, prelude::*, px, AsyncApp, App, SharedString, Window};

use crate::icons::{icon, CIRCLE_CHECK};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::form::{debug_json, field, string, CriteriaMode, Form, FormExt, Mode, Schema};
use crate::ui::spinner::{Spinner, SpinnerSize};
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Default, Debug, PartialEq)]
struct SignUp {
    username: String,
    password: String,
}

const TAKEN: [&str; 3] = ["admin", "shadcn", "hyuskui"];

/// Stands in for a request to your backend: it answers after 800ms.
async fn username_available(username: String, cx: AsyncApp) -> Result<(), SharedString> {
    cx.background_executor().timer(Duration::from_millis(800)).await;
    if TAKEN.contains(&username.to_lowercase().as_str()) {
        Err(format!("\"{username}\" is already taken.").into())
    } else {
        Ok(())
    }
}

fn sign_up_schema() -> Schema<SignUp> {
    Schema::<SignUp>::new()
        .field(
            field!(username),
            string()
                .min(3, "Username must be at least 3 characters.")
                .refine(
                    |name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                    "Use letters, numbers and underscores.",
                ),
        )
        .field_async(field!(username), username_available)
        .field(
            field!(password),
            string()
                .min(8, "At least 8 characters.")
                .refine(|password| password.chars().any(|c| c.is_ascii_digit()), "At least one number.")
                .refine(|password| password.chars().any(|c| c.is_ascii_uppercase()), "At least one capital letter."),
        )
}

pub fn form_async_validation(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-async-validation", cx, |_, _| {
        Form::new(SignUp::default())
            .schema(sign_up_schema())
            .mode(Mode::OnChange)
            .criteria_mode(CriteriaMode::All)
            .on_success(|values, _, cx| {
                toast(Toast::new("You submitted the following values:").code(debug_json(values)), cx)
            })
    });
    let username = form.input(field!(username), window, cx, |input| input.placeholder("ada_l"));
    let password = form.input(field!(password), window, cx, |input| input.password().placeholder("••••••••"));
    let theme = cx.theme();
    let (muted, foreground) = (theme.muted_foreground, theme.foreground);
    let f = form.read(cx);

    let state = f.get_field_state("username");
    let status = if state.is_validating {
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_color(muted)
                .child(Spinner::new().size(SpinnerSize::Sm).color(muted))
                .child("Checking availability…"),
        )
    } else if state.is_dirty && !state.invalid {
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_color(foreground)
                .child(icon(CIRCLE_CHECK).size(px(14.)).text_color(foreground))
                .child("Username is available."),
        )
    } else {
        None
    };

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Create an account")
                .description("Pick a username and a password.")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_6()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(f.field("username").label("Username").child(username))
                                .children(status.map(|status| status.text_sm())),
                        )
                        .child(f.field("password").label("Password").child(password)),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-async-validation-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(
                            Button::new(
                                "form-async-validation-save",
                                if f.is_submitting() { "Checking…" } else { "Create account" },
                            )
                            .disabled(f.is_submitting())
                            .on_click(form.handle_submit()),
                        ),
                ),
        )
        .child(Toaster::new())
}
