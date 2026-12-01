//! Size
//!
//! `CardSize::Sm` tightens the gaps and inset from 16px to 12px and the title to 14px, for
//! dense layouts.
//! @order 1

use gpui::{div, prelude::*, px, svg, App, Window};

use crate::icons::CHEVRON_RIGHT;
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
    div().w(px(320.0)).child(
        Card::new()
            .size(CardSize::Sm)
            .title("Scheduled reports")
            .description("Weekly snapshots. No more manual exports.")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .py_2()
                    .text_sm()
                    .children(STEPS.into_iter().map(|step| {
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                svg()
                                    .data(CHEVRON_RIGHT)
                                    .flex_none()
                                    .mt(px(2.0))
                                    .size(px(16.0))
                                    .text_color(theme.muted_foreground),
                            )
                            .child(step)
                    })),
            )
            .footer(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Button::new("card-size-setup", "Set up scheduled reports").size(ButtonSize::Sm))
                    .child(
                        Button::new("card-size-news", "See what's new")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm),
                    ),
            ),
    )
}
