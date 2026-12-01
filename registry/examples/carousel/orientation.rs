//! Orientation
//!
//! A vertical carousel, two slides in view.
//! @order 3
//! @height 480

use gpui::{div, prelude::*, px, App, Context, FontWeight, Pixels, Window};

use crate::theme::ActiveTheme;
use crate::ui::carousel::{Carousel, CarouselOrientation as CarouselOrientationKind};

/// A numbered slide: shadcn's `Card` with its `CardContent`, inside a `p-1` wrapper.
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
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_6()
                    .text_size(text)
                    .line_height(px(36.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(number.to_string()),
            ),
    )
}

#[derive(Default)]
pub struct CarouselOrientation {
    index: usize,
}

impl Render for CarouselOrientation {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Carousel::new("carousel-orientation", self.index)
            .orientation(CarouselOrientationKind::Vertical)
            .size(px(270.0))
            .cross_size(px(320.0))
            .per_view(2)
            .spacing(px(4.0))
            .slides((1..=5).map(|number| slide(number, px(30.0), cx)))
            .on_change(cx.listener(|this, index: &usize, _, cx| {
                this.index = *index;
                cx.notify();
            }))
    }
}
