//! Stepper
//!
//! Guests and nights for a booking: − and + step the count, and stop at the ends of the range.
//! @order 13

use gpui::{div, prelude::*, px, Context, Window};

use crate::ios::kit::{grouped_background, safe_area};
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::stepper::Stepper;
use crate::theme::ActiveTheme;

pub struct Booking {
    guests: i64,
    nights: i64,
}

impl Default for Booking {
    fn default() -> Self {
        Self { guests: 2, nights: 1 }
    }
}

impl Render for Booking {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let safe = safe_area(window, cx);
        let plural = |n: i64, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        div()
            .size_full()
            .bg(grouped_background(theme))
            .text_color(theme.foreground)
            .pt(safe.top)
            .child(
                List::new().section(
                    ListSection::new()
                        .header("Booking")
                        .footer("Up to 8 guests and 14 nights.")
                        .row(ListRow::new("guests", plural(self.guests, "Guest", "Guests")).trailing(
                            Stepper::new("guests", self.guests).range(1, 8).on_change(cx.listener(
                                |this, value: &i64, _, cx| {
                                    this.guests = *value;
                                    cx.notify();
                                },
                            )),
                        ))
                        .row(ListRow::new("nights", plural(self.nights, "Night", "Nights")).trailing(
                            Stepper::new("nights", self.nights).range(1, 14).on_change(cx.listener(
                                |this, value: &i64, _, cx| {
                                    this.nights = *value;
                                    cx.notify();
                                },
                            )),
                        )),
                ),
            )
            .child(div().h(px(0.0)))
    }
}
