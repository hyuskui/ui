use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::carousel::Carousel;

#[derive(Default)]
pub struct CarouselView {
    index: usize,
}

impl Render for CarouselView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        Carousel::new("carousel", self.index)
            .slide_width(px(240.0))
            .dots(true)
            .slides((1..=5).map(|number| {
                // A small gap between slides, like shadcn's `pl-1` items.
                div().px_1().child(
                    div()
                        .h(px(232.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme.radius)
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.card)
                        .text_color(theme.card_foreground)
                        .text_size(px(36.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(number.to_string()),
                )
            }))
            .on_change(cx.listener(|this, index: &usize, _, cx| {
                this.index = *index;
                cx.notify();
            }))
    }
}
