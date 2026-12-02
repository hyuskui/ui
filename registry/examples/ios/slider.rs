//! Slider
//!
//! Display brightness with sun icons at each end, and a tinted slider for text size. Drag the
//! thumb or tap the track.
//! @order 12

use gpui::{div, prelude::*, px, Context, Window};

use crate::icons::{MOON, SUN};
use crate::ios::kit::{grouped_background, safe_area, system};
use crate::ios::list::{List, ListSection};
use crate::ios::slider::Slider;
use crate::theme::ActiveTheme;

pub struct Brightness {
    brightness: f32,
    text_size: f32,
}

impl Default for Brightness {
    fn default() -> Self {
        Self { brightness: 0.6, text_size: 0.35 }
    }
}

impl Render for Brightness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let safe = safe_area(window, cx);
        let row = |slider| div().w_full().px(px(16.0)).child(slider);
        div()
            .size_full()
            .bg(grouped_background(theme))
            .text_color(theme.foreground)
            .pt(safe.top)
            .child(
                List::new()
                    .section(
                        ListSection::new()
                            .header("Brightness")
                            .child(row(Slider::new("brightness", self.brightness).icons(MOON, SUN).on_change(
                                cx.listener(|this, value: &f32, _, cx| {
                                    this.brightness = *value;
                                    cx.notify();
                                }),
                            ))),
                    )
                    .section(
                        ListSection::new()
                            .header("Text Size")
                            .footer(format!("{}% larger than the default.", (self.text_size * 100.0).round() as i32))
                            .child(row(Slider::new("text-size", self.text_size).tint(system::orange()).on_change(
                                cx.listener(|this, value: &f32, _, cx| {
                                    this.text_size = *value;
                                    cx.notify();
                                }),
                            ))),
                    ),
            )
    }
}
