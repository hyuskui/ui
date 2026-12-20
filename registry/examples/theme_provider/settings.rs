//! Settings Row
//!
//! `set_theme_mode` from any control, here a row of buttons in a settings page. `theme_mode`
//! reads the choice back.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::icons::{icon, MONITOR, MOON, SUN};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::theme_provider::{set_theme_mode, theme_mode, ThemeMode};

#[derive(Default)]
pub struct ThemeProviderSettings;

impl Render for ThemeProviderSettings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let chosen = theme_mode(cx);
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(24.0))
            .w(px(400.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(theme.foreground)
                            .child("Theme"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child("System follows your computer."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(4.0))
                    .children(ThemeMode::ALL.into_iter().map(|mode| {
                        let glyph = match mode {
                            ThemeMode::Light => SUN,
                            ThemeMode::Dark => MOON,
                            ThemeMode::System => MONITOR,
                        };
                        Button::new(mode.key(), mode.label())
                            .variant(if mode == chosen {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .size(ButtonSize::Sm)
                            .leading(icon(glyph).text_color(theme.foreground))
                            .on_click(move |_, _, cx| set_theme_mode(mode, cx))
                    })),
            )
    }
}
