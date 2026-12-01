//! API
//!
//! Reads the current slide and the slide count from the carousel's state.
//! @order 4

use gpui::{div, prelude::*, px, App, Context, FontWeight, Pixels, Window};

use crate::theme::ActiveTheme;
use crate::ui::carousel::Carousel;

const SLIDES: usize = 5;

/// A numbered card with a square content area, inset 1px (`m-px`).
fn slide(number: usize, text: Pixels, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div().m_px().child(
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
                    .h(px(316.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_6()
                    .text_size(text)
                    .line_height(px(40.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(number.to_string()),
            ),
    )
}

#[derive(Default)]
pub struct CarouselApi {
    index: usize,
}

impl Render for CarouselApi {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        div()
            .w(px(320.0))
            .child(
                Carousel::new("carousel-api", self.index)
                    .size(px(320.0))
                    .slides((1..=SLIDES).map(|number| slide(number, px(36.0), cx)))
                    .on_change(cx.listener(|this, index: &usize, _, cx| {
                        this.index = *index;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .py_2()
                    .flex()
                    .justify_center()
                    .text_sm()
                    .text_color(muted)
                    .child(format!("Slide {} of {}", self.index + 1, SLIDES)),
            )
    }
}
