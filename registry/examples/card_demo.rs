use gpui::{div, prelude::*, px, App, Context, Div, ElementId, Entity, Pixels, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::input::TextInput;
use crate::ui::label::Label;

#[derive(Default)]
pub struct CardDemo;

impl Render for CardDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().max_w(px(384.0)).child(login_card("card-demo", None, window, cx))
    }
}

/// shadcn's login card, shared with the spacing example. `spacing` overrides the card's inset.
pub fn login_card(id: &'static str, spacing: Option<Pixels>, window: &mut Window, cx: &mut App) -> Card {
    let email = window.use_keyed_state(key(id, "email"), cx, |_, cx| TextInput::new(cx).placeholder("m@example.com"));
    let password = window.use_keyed_state(key(id, "password"), cx, |_, cx| TextInput::new(cx).password());
    let card = Card::new()
        .title("Login to your account")
        .description("Enter your email below to login to your account")
        .action(Button::new(key(id, "sign-up"), "Sign Up").variant(ButtonVariant::Link))
        .child(div().flex().flex_col().gap_6().child(field("Email", None, email)).child(field(
            "Password",
            Some(
                div()
                    .ml_auto()
                    .text_sm()
                    .cursor_pointer()
                    .hover(|style| style.underline())
                    .child("Forgot your password?"),
            ),
            password,
        )))
        .footer(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_2()
                .child(Button::new(key(id, "login"), "Login"))
                .child(Button::new(key(id, "google"), "Login with Google").variant(ButtonVariant::Outline)),
        );
    match spacing {
        Some(spacing) => card.spacing(spacing),
        None => card,
    }
}

fn key(id: &str, part: &str) -> ElementId {
    ElementId::Name(format!("{id}-{part}").into())
}

fn field(label: &'static str, extra: Option<Div>, input: Entity<TextInput>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().flex().items_center().child(Label::new(label)).children(extra))
        .child(input)
}
