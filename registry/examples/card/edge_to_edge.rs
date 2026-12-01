//! Edge to Edge
//!
//! Pull a section out to the card's edges with a negative margin of the card spacing, here a
//! scrolling terms panel that runs into the footer.
//! @order 3

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;

const TERMS: [&str; 4] = [
    "These terms govern your use of the workspace, including access to shared documents, project files, and collaboration tools.",
    "You are responsible for the content you upload and for ensuring that your team has the appropriate permissions to view or edit it.",
    "We may update features or limits as the service evolves. When those changes materially affect your workflow, we will notify your workspace administrators.",
    "By continuing, you agree to keep your account credentials secure and to follow your organization's acceptable use policies.",
];

pub fn card_edge_to_edge(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    // The card's default spacing, which the panel cancels on its sides and bottom.
    let spacing = px(16.0);
    div().w(px(384.0)).child(
        Card::new()
            .title("Terms of Service")
            .description("Review the terms before accepting the agreement.")
            .child(
                div()
                    .id("card-edge-to-edge-terms")
                    .mx(-spacing)
                    .mb(-spacing)
                    .max_h(px(192.0))
                    .overflow_y_scroll()
                    .border_t_1()
                    .border_color(theme.border)
                    .bg(theme.muted.opacity(0.5))
                    .px(spacing)
                    .py_4()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .text_sm()
                    // leading-relaxed
                    .line_height(px(22.75))
                    .children(TERMS),
            )
            .footer(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(Button::new("card-edge-decline", "Decline").variant(ButtonVariant::Outline))
                    .child(Button::new("card-edge-accept", "Accept")),
            ),
    )
}
