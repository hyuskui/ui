//! signup-02
//!
//! A two column signup page with a cover image.
//! @order 2

use gpui::{div, prelude::*, px, svg, App, Context, Div, Entity, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::label::Label;

// Lucide icons and brand marks. GPUI tints SVGs with the text color.
const GALLERY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 2h10"/><path d="M5 6h14"/><rect width="18" height="12" x="3" y="10" rx="2"/></svg>"#;
const IMAGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/></svg>"#;
const GITHUB: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="black" d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"/></svg>"#;

/// A two column signup page with a cover image. Inputs live in keyed state; wire submit to your auth.
#[derive(Default)]
pub struct Signup02;

impl Render for Signup02 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = window.use_keyed_state("name", cx, |_, cx| TextInput::new(cx).placeholder("John Doe"));
        let email = window.use_keyed_state("email", cx, |_, cx| TextInput::new(cx).placeholder("m@example.com"));
        let password = window.use_keyed_state("password", cx, |_, cx| TextInput::new(cx).password());
        let confirm = window.use_keyed_state("confirm", cx, |_, cx| TextInput::new(cx).password());
        let theme = cx.theme().clone();
        let form = div()
            .w(px(320.0))
            .flex()
            .flex_col()
            .gap_4()
            .child(div()
                        .flex()
                        .flex_col()
                        .gap_1().items_center().text_center()
                        .child(div().text_2xl().font_weight(FontWeight::BOLD).child("Create your account"))
                        .child(div().text_sm().text_color(theme.muted_foreground).child("Fill in the form below to create your account")))
            .child(Field::new().label("Full Name").child(name.clone()))
                    .child(Field::new().label("Email").description("We'll use this to contact you. We will not share your email with anyone else.").child(email.clone()))
                    .child(Field::new().label("Password").description("Must be at least 8 characters long.").child(password.clone()))
                    .child(Field::new().label("Confirm Password").description("Please confirm your password.").child(confirm.clone()))
            .child(Button::new("submit", "Create Account"))
            .child(divider("Or continue with", cx))
            .child(social("github", "Sign up with GitHub", GITHUB, cx))
            .child(switch_line("Already have an account?", "Sign in"));
        // Two columns: the form on the left under the brand, a cover image on the right.
        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .px_10()
                    .py_6()
                    .child(brand(cx))
                    .child(div().flex_1().flex().items_center().justify_center().child(form)),
            )
            .child(div().flex_1().child(cover(cx)))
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
                .child(svg().data(GALLERY).size(px(16.0)).text_color(theme.primary_foreground)),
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
