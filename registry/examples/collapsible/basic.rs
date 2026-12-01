//! Basic
//!
//! A trigger row that reveals more content below it. The section is tinted while open.
//! @order 1
//! @height 288

use gpui::{div, prelude::*, px, radians, FontWeight, Transformation, Window};

use crate::icons::{icon, CHEVRON_DOWN};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize};
use crate::ui::card::Card;
use crate::ui::collapsible::Collapsible;

#[derive(Default)]
pub struct CollapsibleBasic {
    open: bool,
}

impl Render for CollapsibleBasic {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let muted = theme.muted;
        // shadcn's full-width ghost button: the label on the left, the chevron pushed right.
        let trigger = div()
            .id("product-trigger")
            .flex()
            .items_center()
            .gap(px(6.0))
            .h(px(32.0))
            .px(px(11.0))
            .rounded(theme.radius_lg())
            .text_sm()
            .line_height(px(20.0))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(move |style| style.bg(muted))
            .child("Product details")
            .child(div().flex_1())
            .child(
                icon(CHEVRON_DOWN)
                    .text_color(theme.foreground)
                    .when(self.open, |this| this.with_transformation(Transformation::rotate(radians(std::f32::consts::PI)))),
            );

        let content = div()
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .p(px(10.0))
            .pt_0()
            .text_sm()
            .line_height(px(20.0))
            .child("This panel can be expanded or collapsed to reveal additional content.")
            .child(Button::new("learn-more", "Learn More").size(ButtonSize::Xs));

        // shadcn's preview keeps the card at its top edge while it opens and closes.
        div().w(px(384.0)).min_h(px(208.0)).child(
            Card::new().child(
                div()
                    .rounded(theme.radius_md())
                    .when(self.open, |this| this.bg(muted))
                    .child(
                        Collapsible::new("product", self.open)
                            .trigger(trigger)
                            .content(content)
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.open = *open;
                                cx.notify();
                            })),
                    ),
            ),
        )
    }
}
