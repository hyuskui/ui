//! signup-01
//!
//! A simple signup form.
//! @order 1

use gpui::{div, prelude::*, px, svg, App, Context, Div, Entity, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::Card;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::label::Label;

// Lucide icons and brand marks. GPUI tints SVGs with the text color.
const GALLERY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 2h10"/><path d="M5 6h14"/><rect width="18" height="12" x="3" y="10" rx="2"/></svg>"#;
const IMAGE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/></svg>"#;
const GOOGLE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="black" d="M12.48 10.92v3.28h7.84c-.24 1.84-.853 3.187-1.787 4.133-1.147 1.147-2.933 2.4-6.053 2.4-4.827 0-8.6-3.893-8.6-8.72s3.773-8.72 8.6-8.72c2.6 0 4.507 1.027 5.907 2.347l2.307-2.307C18.747 1.44 16.133 0 12.48 0 5.867 0 .307 5.387.307 12s5.56 12 12.173 12c3.573 0 6.267-1.173 8.373-3.36 2.16-2.16 2.84-5.213 2.84-7.667 0-.76-.053-1.467-.173-2.053H12.48z"/></svg>"#;

/// A simple signup form. Inputs live in keyed state; wire submit to your auth.
#[derive(Default)]
pub struct Signup01;

impl Render for Signup01 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = window.use_keyed_state("name", cx, |_, cx| TextInput::new(cx).placeholder("John Doe"));
        let email = window.use_keyed_state("email", cx, |_, cx| TextInput::new(cx).placeholder("m@example.com"));
        let password = window.use_keyed_state("password", cx, |_, cx| TextInput::new(cx).password());
        let confirm = window.use_keyed_state("confirm", cx, |_, cx| TextInput::new(cx).password());
        let theme = cx.theme().clone();
        let form = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Field::new().label("Full Name").child(name.clone()))
                    .child(Field::new().label("Email").description("We'll use this to contact you. We will not share your email with anyone else.").child(email.clone()))
                    .child(Field::new().label("Password").description("Must be at least 8 characters long.").child(password.clone()))
                    .child(Field::new().label("Confirm Password").description("Please confirm your password.").child(confirm.clone()))
            .child(div().flex().flex_col().gap_3().child(Button::new("submit", "Create Account"))
                            .child(social("google", "Sign up with Google", GOOGLE, cx)))
            .child(switch_line("Already have an account?", "Sign in"));
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().w(px(384.0)).child(Card::new().title("Create an account").description("Enter your information below to create your account").child(form)))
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
