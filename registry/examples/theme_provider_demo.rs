use gpui::{div, prelude::*, px, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::theme_provider::ModeToggle;

#[derive(Default)]
pub struct ThemeProviderDemo;

impl Render for ThemeProviderDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        // Top-aligned with room below for the menu.
        div()
            .flex()
            .items_start()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .w(px(240.0))
                    .p(px(16.0))
                    .rounded(theme.radius_xl())
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.card)
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(theme.card_foreground)
                            .child("Appearance"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child("Every component reads the theme the toggle picks."),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(Button::new("theme-provider-demo-primary", "Save"))
                            .child(
                                Button::new("theme-provider-demo-outline", "Cancel").variant(ButtonVariant::Outline),
                            ),
                    ),
            )
            .child(ModeToggle::new("theme-provider-demo-toggle"))
    }
}
