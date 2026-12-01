use gpui::{div, prelude::*, px, App, Context, FontWeight, Pixels, Window};

use crate::theme::ActiveTheme;
use crate::ui::carousel::Carousel;

/// A numbered slide: shadcn's `Card` with a square `CardContent`, inside a `p-1` wrapper.
fn slide(number: usize, text: Pixels, cx: &App) -> impl IntoElement {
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
                    .h(px(310.0))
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
pub struct CarouselDemo {
    index: usize,
}

impl Render for CarouselDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `max-w-xs` at this width.
        Carousel::new("carousel-demo", self.index)
            .size(px(320.0))
            .slides((1..=5).map(|number| slide(number, px(36.0), cx)))
            .on_change(cx.listener(|this, index: &usize, _, cx| {
                this.index = *index;
                cx.notify();
            }))
    }
}
