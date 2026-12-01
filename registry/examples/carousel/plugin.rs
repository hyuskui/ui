//! Plugins
//!
//! Advances every 2 seconds, like Embla's Autoplay plugin. Resting the pointer on it pauses
//! the timer; using the buttons stops it.
//! @order 5

use std::time::Duration;

use gpui::{div, prelude::*, px, App, Context, FontWeight, Pixels, Task, Window};

use crate::theme::ActiveTheme;
use crate::ui::carousel::Carousel;

const SLIDES: usize = 5;
const DELAY: Duration = Duration::from_millis(2000);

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
pub struct CarouselPlugin {
    index: usize,
    /// `stopOnInteraction`: a click on the controls ends the autoplay for good.
    stopped: bool,
    timer: Option<Task<()>>,
}

impl CarouselPlugin {
    /// Starts a fresh 2-second countdown to the next slide, like the plugin's `reset`.
    fn schedule(&mut self, cx: &mut Context<Self>) {
        self.timer = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(DELAY).await;
            let advanced = this.update(cx, |this, cx| {
                // Embla's autoplay loops back to the first slide after the last.
                this.index = (this.index + 1) % SLIDES;
                cx.notify();
            });
            if advanced.is_err() {
                return;
            }
        }));
    }
}

impl Render for CarouselPlugin {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.timer.is_none() && !self.stopped {
            self.schedule(cx);
        }
        div()
            .id("carousel-plugin-hover")
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if this.stopped {
                    return;
                }
                if *hovered {
                    // `onMouseEnter={plugin.stop}`.
                    this.timer = None;
                } else {
                    // `onMouseLeave={plugin.reset}`.
                    this.schedule(cx);
                }
            }))
            .child(
                Carousel::new("carousel-plugin", self.index)
                    .size(px(320.0))
                    .slides((1..=SLIDES).map(|number| slide(number, px(36.0), cx)))
                    .on_change(cx.listener(|this, index: &usize, _, cx| {
                        this.index = *index;
                        this.stopped = true;
                        this.timer = None;
                        cx.notify();
                    })),
            )
    }
}
