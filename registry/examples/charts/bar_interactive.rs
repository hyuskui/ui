//! Bar Chart - Interactive
//!
//! Ninety days of visits. The header's two totals switch which device the bars show.
//! @order 1

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::chart::{chart_colors, Chart, ChartKind, ChartSeries};

const MONTHS: [&str; 3] = ["Apr", "May", "Jun"];
const DAYS_IN: [usize; 3] = [30, 31, 30];

/// One row per day from April 1 to June 30: the date label and the desktop and mobile visits.
fn visits() -> Vec<(SharedString, f64, f64)> {
    // A fixed pseudo-random walk, so the chart looks the same on every load.
    let mut seed: u32 = 11;
    let mut next = move || {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        f64::from((seed >> 16) & 0x7fff) / 32_767.0
    };
    let mut rows = Vec::new();
    for (month, days) in MONTHS.iter().zip(DAYS_IN) {
        for day in 1..=days {
            let t = rows.len() as f64;
            let desktop = 230.0 + 110.0 * (t / 6.0).sin() + 150.0 * next();
            let mobile = 150.0 + 80.0 * (t / 5.0 + 2.0).sin() + 120.0 * next();
            rows.push((SharedString::from(format!("{month} {day}")), desktop.round(), mobile.round()));
        }
    }
    rows
}

/// 24828 as "24,828".
fn with_commas(value: f64) -> String {
    let digits = format!("{:.0}", value);
    let mut out = String::new();
    for (ix, digit) in digits.chars().enumerate() {
        if ix > 0 && (digits.len() - ix) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[derive(Default)]
pub struct BarInteractive {
    /// Showing mobile instead of desktop.
    mobile: bool,
}

impl Render for BarInteractive {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Cloned, so the tab buttons below can borrow `cx` for their click listeners.
        let theme = cx.theme().clone();
        let colors = chart_colors(&theme);
        let rows = visits();
        let total = |pick: fn(&(SharedString, f64, f64)) -> f64| rows.iter().map(pick).sum::<f64>();
        let totals = [("Desktop", total(|row| row.1)), ("Mobile", total(|row| row.2))];

        let tab = |ix: usize, cx: &mut Context<Self>| {
            let (label, value) = totals[ix];
            let selected = self.mobile == (ix == 1);
            div()
                .id(("device", ix))
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(4.0))
                .px(px(24.0))
                .py(px(16.0))
                .border_l_1()
                .border_color(theme.border)
                .cursor_pointer()
                .when(selected, |this| this.bg(theme.muted))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.mobile = ix == 1;
                    cx.notify();
                }))
                .child(div().text_xs().text_color(theme.muted_foreground).child(label))
                .child(
                    div()
                        .text_size(px(24.0))
                        .line_height(px(28.0))
                        .font_weight(FontWeight::BOLD)
                        .child(with_commas(value)),
                )
        };

        let header = div()
            .flex()
            .items_stretch()
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(px(6.0))
                    .px(px(24.0))
                    .py(px(20.0))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Bar Chart - Interactive"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child("Showing total visitors for the last 3 months"),
                    ),
            )
            .child(tab(0, cx))
            .child(tab(1, cx));

        let (label, color) = if self.mobile { ("Mobile", colors[1]) } else { ("Desktop", colors[0]) };
        let series = ChartSeries::new(label, rows.iter().map(|row| if self.mobile { row.2 } else { row.1 })).color(color);

        // Wrapped to fill the preview, so the card sits at the top like the others.
        div().size_full().child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(24.0))
                .pb(px(24.0))
                .rounded(theme.radius * 1.5)
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .text_color(theme.card_foreground)
                .overflow_hidden()
                .child(header)
                .child(
                    div().px(px(24.0)).child(
                        Chart::new("bar-interactive", ChartKind::Bar).recharts_ticks(true)
                            .categories(rows.iter().map(|row| row.0.clone()))
                            .series(series)
                            .y_axis(false)
                            .legend(false)
                            .bar_radius(px(2.0))
                            .height(px(250.0)),
                    ),
                ),
        )
    }
}
