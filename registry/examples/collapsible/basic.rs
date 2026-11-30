//! Basic
//!
//! A card whose header row is the trigger. The chevron flips to show which way the section will
//! move.
//! @order 2

use gpui::{div, prelude::*, px, svg, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::collapsible::Collapsible;

const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;
const CHEVRON_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m18 15-6-6-6 6"/></svg>"#;

#[derive(Default)]
pub struct CollapsibleBasic {
    open: bool,
}

impl Render for CollapsibleBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child("Product details"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child("Walnut desk organizer, 3 compartments"),
                    ),
            )
            .child(
                svg()
                    .data(if self.open { CHEVRON_UP } else { CHEVRON_DOWN })
                    .size(px(16.0))
                    .text_color(theme.muted_foreground),
            );
        let row = |label: &'static str, value: &'static str| {
            div()
                .flex()
                .justify_between()
                .text_sm()
                .child(div().text_color(theme.muted_foreground).child(label))
                .child(value)
        };

        div()
            .w(px(350.0))
            .p_4()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .child(
                Collapsible::new("collapsible-basic", self.open)
                    .trigger(header)
                    .content(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .mt_4()
                            .pt_4()
                            .border_t_1()
                            .border_color(theme.border)
                            .child(row("Material", "Solid walnut"))
                            .child(row("Dimensions", "32 x 12 x 8 cm"))
                            .child(row("Ships in", "2-3 business days"))
                            .child(div().mt_2().child(Button::new("collapsible-basic-cart", "Add to cart").size(ButtonSize::Sm))),
                    )
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    })),
            )
    }
}
