//! Controlled
//!
//! The bar redraws from whatever value the view holds. Here a slider sets it.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::progress::Progress;
use crate::ui::slider::Slider;

pub struct ProgressControlled {
    value: f32,
}

// Starts half full, so `Default` is written out instead of derived.
impl Default for ProgressControlled {
    fn default() -> Self {
        Self { value: 50.0 }
    }
}

impl Render for ProgressControlled {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_6()
            .w(px(384.0))
            .child(Progress::new(self.value).id("progress-controlled").label("Progress").show_value(true))
            .child(
                Slider::new("progress-controlled", self.value).on_change(cx.listener(
                    |this, value: &f32, _, cx| {
                        this.value = *value;
                        cx.notify();
                    },
                )),
            )
    }
}
