//! Area Chart - Interactive
//!
//! Ninety days of visits with a range picker. Labels thin out on their own when there are
//! too many days to fit.
//! @order 1

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::chart::{Curve, chart_colors, Chart, ChartKind, ChartSeries, Indicator};
use crate::ui::select::{Select, SelectOption};

const MONTHS: [&str; 3] = ["Apr", "May", "Jun"];
const DAYS_IN: [usize; 3] = [30, 31, 30];

/// One row per day from April 1 to June 30: the date label and the desktop and mobile visits.
fn visits() -> Vec<(SharedString, f64, f64)> {
    // A fixed pseudo-random walk, so the chart looks the same on every load.
    let mut seed: u32 = 7;
    let mut next = move || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        f64::from((seed >> 16) & 0x7fff) / 32_767.0
    };
    let mut rows = Vec::new();
    for (month, days) in MONTHS.iter().zip(DAYS_IN) {
        for day in 1..=days {
            let t = rows.len() as f64;
            let desktop = 220.0 + 120.0 * (t / 5.0).sin() + 140.0 * next();
            let mobile = 140.0 + 90.0 * (t / 4.0 + 1.0).sin() + 110.0 * next();
            rows.push((SharedString::from(format!("{month} {day}")), desktop.round(), mobile.round()));
        }
    }
    rows
}

pub struct AreaInteractive {
    range: SharedString,
    open: bool,
}

impl Default for AreaInteractive {
    fn default() -> Self {
        Self { range: "90d".into(), open: false }
    }
}

impl Render for AreaInteractive {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        // shadcn draws mobile first, under desktop, each in its configured color.
        let colors = chart_colors(theme);
        let days = match self.range.as_ref() {
            "30d" => 30,
            "7d" => 7,
            _ => 90,
        };
        let rows = visits();
        let rows = &rows[rows.len() - days..];

        let header = div()
            .flex()
            .items_start()
            .justify_between()
            .gap_4()
            .px(px(24.0))
            .pb(px(20.0))
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Area Chart - Interactive"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child("Showing total visitors for the last 3 months"),
                    ),
            )
            .child(
                Select::new("range", Some(self.range.clone()), self.open)
                    .width(px(160.0))
                    .option(SelectOption::new("90d", "Last 3 months"))
                    .option(SelectOption::new("30d", "Last 30 days"))
                    .option(SelectOption::new("7d", "Last 7 days"))
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.range = value.clone();
                        cx.notify();
                    }))
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    })),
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
            .child(header)
            .child(
                div().px(px(24.0)).child(
                    Chart::new("area-interactive", ChartKind::Area).recharts_ticks(true)
                    .curve(Curve::Natural)
                        .categories(rows.iter().map(|row| row.0.clone()))
                        .series(ChartSeries::new("Mobile", rows.iter().map(|row| row.2)).color(colors[1]))
                        .series(ChartSeries::new("Desktop", rows.iter().map(|row| row.1)).color(colors[0]))
                        .stacked(true)
                        .gradient(true)
                        .y_axis(false)
                        .indicator(Indicator::Dot)
                        .height(px(250.0)),
                ),
            ),
        )
    }
}
