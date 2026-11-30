//! Settings Panel
//!
//! Advanced fields stay out of the way until asked for. The radius input is always shown;
//! "More options" reveals separate X and Y radii.
//! @order 3

use gpui::{div, prelude::*, px, svg, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::collapsible::Collapsible;
use crate::ui::input::TextInput;

const CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;

#[derive(Default)]
pub struct CollapsibleSettingsPanel {
    open: bool,
}

impl Render for CollapsibleSettingsPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Each TextInput owns its text and focus, so it lives in keyed state across renders.
        let radius = window.use_keyed_state("settings-radius", cx, |_, cx| {
            TextInput::new(cx).default_value("8")
        });
        let radius_x = window.use_keyed_state("settings-radius-x", cx, |_, cx| {
            TextInput::new(cx).default_value("8")
        });
        let radius_y = window.use_keyed_state("settings-radius-y", cx, |_, cx| {
            TextInput::new(cx).default_value("8")
        });

        let theme = cx.theme();
        let field = |label: &'static str, input| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .flex_1()
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(label))
                .child(input)
        };
        let trigger = div()
            .flex()
            .items_center()
            .gap_1()
            .mt_4()
            .text_sm()
            .text_color(theme.muted_foreground)
            .hover(|style| style.text_color(theme.foreground))
            .child(
                svg()
                    .data(if self.open { CHEVRON_DOWN } else { CHEVRON_RIGHT })
                    .size(px(16.0))
                    .text_color(theme.muted_foreground),
            )
            .child(if self.open { "Fewer options" } else { "More options" });

        div()
            .w(px(320.0))
            .p_4()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child("Radius"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child("Set the corner radius of the element."),
                    ),
            )
            .child(field("Radius", radius))
            .child(
                Collapsible::new("settings-more", self.open)
                    .trigger(trigger)
                    .content(
                        div()
                            .flex()
                            .gap_3()
                            .mt_3()
                            .child(field("Radius X", radius_x))
                            .child(field("Radius Y", radius_y)),
                    )
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    })),
            )
    }
}
