//! signup-04
//!
//! A signup page with form and image.
//! @order 4

use std::sync::{Arc, LazyLock};

use gpui::{div, img, prelude::*, px, svg, App, Context, Div, Entity, FontWeight, Image, ImageFormat, Img, ObjectFit, Window};

use crate::theme::ActiveTheme;
use crate::ui::card::Card;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::label::Label;
use crate::icons::{APPLE, GALLERY_VERTICAL_END, GOOGLE, META};

/// A signup page with form and image. Inputs live in keyed state; wire submit to your auth.
#[derive(Default)]
pub struct Signup04;

impl Render for Signup04 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let email = window.use_keyed_state("email", cx, |_, cx| TextInput::new(cx).placeholder("m@example.com"));
        let password = window.use_keyed_state("password", cx, |_, cx| TextInput::new(cx).password());
        let confirm = window.use_keyed_state("confirm", cx, |_, cx| TextInput::new(cx).password());
        let theme = cx.theme().clone();
        let radius = theme.radius * 1.5;
        let form = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_6()
            .p_8()
            .child(div()
                        .flex()
                        .flex_col()
                        .gap_1().items_center().text_center()
                        .child(div().text_xl().font_weight(FontWeight::BOLD).child("Create your account"))
                        .child(div().text_sm().text_color(theme.muted_foreground).child("Enter your email below to create your account")))
            .child(Field::new().label("Email").description("We'll use this to contact you. We will not share your email with anyone else.").child(email.clone()))
                    .child(div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .gap_4()
                                .child(div().flex_1().child(Field::new().label("Password").child(password.clone())))
                                .child(div().flex_1().child(Field::new().label("Confirm Password").child(confirm.clone()))),
                        )
                        .child(div().text_sm().text_color(theme.muted_foreground).child("Must be at least 8 characters long.")))
                    .child(Button::new("submit", "Create Account"))
            .child(divider("Or continue with", cx))
            .child(
                div()
                    .flex()
                    .gap_4()
                    .child(div().flex_1().flex().flex_col().child(social("apple", "", APPLE, cx)))
                    .child(div().flex_1().flex().flex_col().child(social("google", "", GOOGLE, cx)))
                    .child(div().flex_1().flex().flex_col().child(social("meta", "", META, cx))),
            )
            .child(switch_line("Already have an account?", "Sign in"));
        // One card, split: the form on the left, a cover image on the right.
        let card = Card::new()
            .spacing(px(0.0))
            .child(div().flex().child(form).child(div().flex_1().min_w_0().child(cover().rounded_r(radius))));
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(theme.muted)
            .text_color(theme.foreground)
            .child(div().w(px(768.0)).flex().flex_col().gap_6().child(card).child(terms(cx)))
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

/// The cover image, decoded once. A still from a MotionSites background: swap in your own.
static COVER: LazyLock<Arc<Image>> =
    LazyLock::new(|| Arc::new(Image::from_bytes(ImageFormat::Jpeg, include_bytes!("cover.jpg").to_vec())));

/// The cover photo, filling its box and cropped to fit.
fn cover() -> Img {
    img(COVER.clone()).size_full().object_fit(ObjectFit::Cover)
}

/// An outline button with a brand mark; `label` empty for an icon-only button.
fn social(id: &'static str, label: &'static str, icon: &'static [u8], cx: &App) -> Button {
    Button::new(id, label)
        .variant(ButtonVariant::Outline)
        .leading(svg().data(icon).size(px(16.0)).text_color(cx.theme().foreground))
}
