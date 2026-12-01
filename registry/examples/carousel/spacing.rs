//! Spacing
//!
//! A 4px gap between slides instead of 16px.
//! @order 2

use gpui::{div, prelude::*, px, App, Context, FontWeight, Pixels, Window};

use crate::theme::ActiveTheme;
use crate::ui::carousel::Carousel;

/// A numbered slide: shadcn's `Card` with a square `CardContent`, inside a `p-1` wrapper.
fn slide(number: usize, text: Pixels, square: bool, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div().p_1().child(
        div()
            .py_4()
            .rounded(theme.radius_xl())
            .border_1()
            .border_color(theme.foreground.opacity(0.1))
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .child(
                // `aspect-square`: as tall as the card is wide, inside its 1px border.
                div()
                    .when(square, |this| this.h(px((384.0 + 4.0) / 3.0 - 4.0 - 10.0)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_6()
                    .text_size(text)
                    .line_height(px(32.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(number.to_string()),
            ),
    )
}

#[derive(Default)]
pub struct CarouselSpacing {
    index: usize,
}

impl Render for CarouselSpacing {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Carousel::new("carousel-spacing", self.index)
            .size(px(384.0))
            .per_view(3)
            .spacing(px(4.0))
            .slides((1..=5).map(|number| slide(number, px(24.0), true, cx)))
            .on_change(cx.listener(|this, index: &usize, _, cx| {
                this.index = *index;
                cx.notify();
            }))
    }
}
