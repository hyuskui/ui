//! Pie Chart - Interactive
//!
//! Pick a month to pull its slice out and show its visitors in the middle.
//! @order 1

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::chart::{PieChart, Slice};
use crate::ui::select::{Select, SelectOption};

const MONTHS: [(&str, &str, f64); 5] = [
    ("january", "January", 186.0),
    ("february", "February", 305.0),
    ("march", "March", 237.0),
    ("april", "April", 173.0),
    ("may", "May", 209.0),
];

pub struct PieInteractive {
    month: SharedString,
    open: bool,
}

impl Default for PieInteractive {
    fn default() -> Self {
        Self { month: "january".into(), open: false }
    }
}

impl Render for PieInteractive {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let active = MONTHS.iter().position(|(key, _, _)| *key == self.month.as_ref()).unwrap_or(0);

        let picker = MONTHS.iter().fold(
            Select::new("month", Some(self.month.clone()), self.open).width(px(140.0)),
            |select, (key, label, _)| select.option(SelectOption::new(*key, *label)),
        );

        let pie = MONTHS.iter().fold(
            PieChart::new("pie-interactive").size(px(260.0)).inner_radius(0.62).caption("Visitors").active(active).legend(false),
            |pie, (_, label, visitors)| pie.slice(Slice::new(*label, *visitors)),
        );

        // Wrapped to fill the preview, so the card sits at the top like the others.
        div().size_full().child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(24.0))
                .py(px(24.0))
                .rounded(theme.radius * 1.5)
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .text_color(theme.card_foreground)
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap_4()
                        .px(px(24.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(div().font_weight(FontWeight::SEMIBOLD).child("Pie Chart - Interactive"))
                                .child(div().text_sm().text_color(theme.muted_foreground).child("January - May 2024")),
                        )
                        .child(
                            picker
                                .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                    this.month = value.clone();
                                    cx.notify();
                                }))
                                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                    this.open = *open;
                                    cx.notify();
                                })),
                        ),
                )
                .child(div().flex().justify_center().child(pie)),
        )
    }
}
