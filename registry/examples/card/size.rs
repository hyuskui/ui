//! Size
//!
//! `CardSize::Sm` tightens the gaps and inset from 24px to 16px for dense layouts.
//! @order 1

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardSize};

const STEPS: [&str; 3] = [
    "Choose a schedule (daily, or weekly).",
    "Send to channels or specific teammates.",
    "Include charts, tables, and key metrics.",
];

pub fn card_size(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div().w(px(340.0)).child(
        Card::new()
            .size(CardSize::Sm)
            .title("Scheduled reports")
            .description("Weekly snapshots. No more manual exports.")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .children(STEPS.into_iter().map(|step| {
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_none()
                                    .size(px(4.0))
                                    .rounded_full()
                                    .bg(theme.muted_foreground),
                            )
                            .child(step)
                    })),
            )
            .footer(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("card-size-setup", "Set up scheduled reports").size(ButtonSize::Sm))
                    .child(
                        Button::new("card-size-news", "See what's new")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm),
                    ),
            ),
    )
}
