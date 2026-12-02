//! Switch
//!
//! iOS toggles in list rows: green when on, one tinted blue, and a disabled one.
//! @order 5

use gpui::{div, prelude::*, Context, Window};

use crate::ios::kit::{grouped_background, system};
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::switch::Switch;
use crate::theme::ActiveTheme;

#[derive(Default)]
pub struct SwitchList {
    wifi_assist: bool,
    low_power: bool,
}

impl Render for SwitchList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(grouped_background(cx.theme()))
            .pt(crate::ios::kit::safe_area(window, cx).top)
            .child(
            List::new().section(
                ListSection::new()
                    .footer("Wi-Fi Assist uses cellular data when Wi-Fi connectivity is poor.")
                    .row(ListRow::new("assist", "Wi-Fi Assist").trailing(
                        Switch::new("assist", self.wifi_assist).on_toggle(cx.listener(|this, on: &bool, _, cx| {
                            this.wifi_assist = *on;
                            cx.notify();
                        })),
                    ))
                    .row(ListRow::new("low-power", "Low Power Mode").trailing(
                        Switch::new("low-power", self.low_power).tint(system::blue()).on_toggle(cx.listener(
                            |this, on: &bool, _, cx| {
                                this.low_power = *on;
                                cx.notify();
                            },
                        )),
                    ))
                    .row(ListRow::new("managed", "Managed by Profile").trailing(Switch::new("managed", true).disabled(true))),
            ),
        )
    }
}
