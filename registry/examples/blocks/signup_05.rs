//! signup-05
//!
//! A simple signup form with social providers.
//! @order 5

use gpui::{div, prelude::*, px, svg, App, Context, Div, Entity, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::label::Label;
use crate::icons::{APPLE, GALLERY_VERTICAL_END, GOOGLE, IMAGE};

/// A simple signup form with social providers. Inputs live in keyed state; wire submit to your auth.
#[derive(Default)]
pub struct Signup05;

impl Render for Signup05 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let email = window.use_keyed_state("email", cx, |_, cx| TextInput::new(cx).placeholder("m@example.com"));
        let theme = cx.theme().clone();
        // No card: a centered column on the page, with only an email to start.
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                // Wide enough for the two "Continue with" buttons side by side.
                div()
                    .w(px(440.0))
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(32.0))
                                    .rounded(px(6.0))
                                    .bg(theme.primary)
                                    .child(svg().data(GALLERY_VERTICAL_END).size(px(20.0)).text_color(theme.primary_foreground)),
                            )
                            .child(div().text_xl().font_weight(FontWeight::BOLD).child("Welcome to Acme Inc."))
                            .child(switch_line("Already have an account?", "Sign in")),
                    )
                    .child(Field::new().label("Email").child(email.clone()))
                    .child(Button::new("submit", "Create Account"))
                    .child(divider("Or", cx))
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(div().flex_1().flex().flex_col().child(social("apple", "Continue with Apple", APPLE, cx)))
                            .child(div().flex_1().flex().flex_col().child(social("google", "Continue with Google", GOOGLE, cx))),
                    )
                    .child(terms(cx)),
            )
    }
}

/// The company mark and name.
fn brand(cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .items_center()
        .gap_2()
        .font_weight(FontWeight::MEDIUM)
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(24.0))
                .rounded(px(6.0))
                .bg(theme.primary)
                .child(svg().data(GALLERY_VERTICAL_END).size(px(16.0)).text_color(theme.primary_foreground)),
        )
        .child("Acme Inc.")
}

/// A password field whose label row also offers the reset link.
fn password_with_reset(input: Entity<TextInput>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .child(Label::new("Password"))
                .child(div().ml_auto().text_sm().cursor_pointer().hover(|style| style.underline()).child("Forgot your password?")),
        )
        .child(input)
}

/// A rule with a word in its middle, such as "Or continue with".
fn divider(text: &'static str, cx: &App) -> Div {
    let theme = cx.theme();
    let line = || div().flex_1().h(px(1.0)).bg(theme.border);
    div().flex().items_center().gap_2().text_sm().text_color(theme.muted_foreground).child(line()).child(text).child(line())
}

/// "Don't have an account? Sign up", with the action underlined.
fn switch_line(question: &'static str, action: &'static str) -> Div {
    div()
        .flex()
        .justify_center()
        .gap_1()
        .text_sm()
        .child(question)
        .child(div().underline().cursor_pointer().child(action))
}

/// The terms line under the form.
fn terms(cx: &App) -> Div {
    let theme = cx.theme();
    let link = |text: &'static str| div().underline().cursor_pointer().child(text);
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap_x(px(4.0))
        .px_6()
        .text_xs()
        .text_color(theme.muted_foreground)
        .child("By clicking continue, you agree to our")
        .child(link("Terms of Service"))
        .child("and")
        .child(link("Privacy Policy."))
}

/// A stand-in for the cover photo: swap in your own `img()`.
fn cover(cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(theme.muted)
        .child(svg().data(IMAGE).size(px(64.0)).text_color(theme.muted_foreground.opacity(0.5)))
}

/// An outline button with a brand mark; `label` empty for an icon-only button.
fn social(id: &'static str, label: &'static str, icon: &'static [u8], cx: &App) -> Button {
    Button::new(id, label)
        .variant(ButtonVariant::Outline)
        .leading(svg().data(icon).size(px(16.0)).text_color(cx.theme().foreground))
}
