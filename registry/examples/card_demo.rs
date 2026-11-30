use gpui::{div, prelude::*, px};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;

pub fn card_demo() -> impl IntoElement {
    Card::new()
        .title("Deploy your build")
        .description("Ship a signed binary to every platform in one step.")
        .child(div().w(px(320.0)).text_sm().child("Targets: macOS, Linux, Windows"))
        .footer(
            div()
                .flex()
                .gap_2()
                .child(Button::new("cancel", "Cancel").variant(ButtonVariant::Outline))
                .child(Button::new("deploy", "Deploy")),
        )
}
