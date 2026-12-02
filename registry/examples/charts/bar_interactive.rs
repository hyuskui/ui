//! Bar Chart - Interactive
//!
//! Ninety-one days of visits. The header's two totals switch which device the bars show.
//! @order 1

use gpui::{div, prelude::*, px, Context, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::chart::{chart_colors, Chart, ChartKind, ChartSeries};

/// shadcn's 91 days, April 1 to June 30 2024: the date as the axis writes it, then the desktop
/// and mobile visits.
const VISITS: [(&str, f64, f64); 91] = [
    ("Apr 1", 222.0, 150.0),
    ("Apr 2", 97.0, 180.0),
    ("Apr 3", 167.0, 120.0),
    ("Apr 4", 242.0, 260.0),
    ("Apr 5", 373.0, 290.0),
    ("Apr 6", 301.0, 340.0),
    ("Apr 7", 245.0, 180.0),
    ("Apr 8", 409.0, 320.0),
    ("Apr 9", 59.0, 110.0),
    ("Apr 10", 261.0, 190.0),
    ("Apr 11", 327.0, 350.0),
    ("Apr 12", 292.0, 210.0),
    ("Apr 13", 342.0, 380.0),
    ("Apr 14", 137.0, 220.0),
    ("Apr 15", 120.0, 170.0),
    ("Apr 16", 138.0, 190.0),
    ("Apr 17", 446.0, 360.0),
    ("Apr 18", 364.0, 410.0),
    ("Apr 19", 243.0, 180.0),
    ("Apr 20", 89.0, 150.0),
    ("Apr 21", 137.0, 200.0),
    ("Apr 22", 224.0, 170.0),
    ("Apr 23", 138.0, 230.0),
    ("Apr 24", 387.0, 290.0),
    ("Apr 25", 215.0, 250.0),
    ("Apr 26", 75.0, 130.0),
    ("Apr 27", 383.0, 420.0),
    ("Apr 28", 122.0, 180.0),
    ("Apr 29", 315.0, 240.0),
    ("Apr 30", 454.0, 380.0),
    ("May 1", 165.0, 220.0),
    ("May 2", 293.0, 310.0),
    ("May 3", 247.0, 190.0),
    ("May 4", 385.0, 420.0),
    ("May 5", 481.0, 390.0),
    ("May 6", 498.0, 520.0),
    ("May 7", 388.0, 300.0),
    ("May 8", 149.0, 210.0),
    ("May 9", 227.0, 180.0),
    ("May 10", 293.0, 330.0),
    ("May 11", 335.0, 270.0),
    ("May 12", 197.0, 240.0),
    ("May 13", 197.0, 160.0),
    ("May 14", 448.0, 490.0),
    ("May 15", 473.0, 380.0),
    ("May 16", 338.0, 400.0),
    ("May 17", 499.0, 420.0),
    ("May 18", 315.0, 350.0),
    ("May 19", 235.0, 180.0),
    ("May 20", 177.0, 230.0),
    ("May 21", 82.0, 140.0),
    ("May 22", 81.0, 120.0),
    ("May 23", 252.0, 290.0),
    ("May 24", 294.0, 220.0),
    ("May 25", 201.0, 250.0),
    ("May 26", 213.0, 170.0),
    ("May 27", 420.0, 460.0),
    ("May 28", 233.0, 190.0),
    ("May 29", 78.0, 130.0),
    ("May 30", 340.0, 280.0),
    ("May 31", 178.0, 230.0),
    ("Jun 1", 178.0, 200.0),
    ("Jun 2", 470.0, 410.0),
    ("Jun 3", 103.0, 160.0),
    ("Jun 4", 439.0, 380.0),
    ("Jun 5", 88.0, 140.0),
    ("Jun 6", 294.0, 250.0),
    ("Jun 7", 323.0, 370.0),
    ("Jun 8", 385.0, 320.0),
    ("Jun 9", 438.0, 480.0),
    ("Jun 10", 155.0, 200.0),
    ("Jun 11", 92.0, 150.0),
    ("Jun 12", 492.0, 420.0),
    ("Jun 13", 81.0, 130.0),
    ("Jun 14", 426.0, 380.0),
    ("Jun 15", 307.0, 350.0),
    ("Jun 16", 371.0, 310.0),
    ("Jun 17", 475.0, 520.0),
    ("Jun 18", 107.0, 170.0),
    ("Jun 19", 341.0, 290.0),
    ("Jun 20", 408.0, 450.0),
    ("Jun 21", 169.0, 210.0),
    ("Jun 22", 317.0, 270.0),
    ("Jun 23", 480.0, 530.0),
    ("Jun 24", 132.0, 180.0),
    ("Jun 25", 141.0, 190.0),
    ("Jun 26", 434.0, 380.0),
    ("Jun 27", 448.0, 490.0),
    ("Jun 28", 149.0, 200.0),
    ("Jun 29", 103.0, 160.0),
    ("Jun 30", 446.0, 400.0),
];

fn visits() -> Vec<(SharedString, f64, f64)> {
    VISITS.iter().map(|&(day, desktop, mobile)| (SharedString::from(day), desktop, mobile)).collect()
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
                // `sm:px-8 sm:py-6`, and `data-[active=true]:bg-muted/50`.
                .px(px(32.0))
                .py(px(24.0))
                .border_l_1()
                .border_color(theme.border)
                .cursor_pointer()
                .when(selected, |this| this.bg(theme.muted.opacity(0.5)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.mobile = ix == 1;
                    cx.notify();
                }))
                .child(div().text_xs().line_height(px(16.0)).text_color(theme.muted_foreground).child(label))
                .child(
                    // `sm:text-3xl leading-none font-bold`.
                    div()
                        .text_size(px(30.0))
                        .line_height(px(30.0))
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
                    .gap(px(4.0))
                    .px(px(24.0))
                    // new-york's `CardTitle`: 16px `leading-none font-semibold`.
                    .child(div().text_base().line_height(px(16.0)).font_weight(FontWeight::SEMIBOLD).child("Bar Chart - Interactive"))
                    .child(
                        div()
                            .text_sm()
                            .line_height(px(20.0))
                            .text_color(theme.muted_foreground)
                            .child("Showing total visitors for the last 3 months"),
                    ),
            )
            .child(tab(0, cx))
            .child(tab(1, cx));

        // The config gives desktop `--chart-2` and mobile `--chart-1`; the tooltip names the
        // series by its `views` key.
        let color = if self.mobile { colors[0] } else { colors[1] };
        let series = ChartSeries::new("Page Views", rows.iter().map(|row| if self.mobile { row.2 } else { row.1 })).color(color);

        // Wrapped to fill the preview, so the card sits at the top like the others.
        div().size_full().child(
            div()
                .w_full()
                .flex()
                .flex_col()
                // new-york's Card: `rounded-xl border shadow-sm`.
                .rounded(theme.radius_xl())
                .shadow_sm()
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .text_color(theme.card_foreground)
                .overflow_hidden()
                .child(header)
                .child(
                    // `sm:p-6` around the chart, below the card's 24px `gap-6`; the chart's
                    // box starts 40px under the header as measured on the live page.
                    div().px(px(24.0)).pt(px(40.0)).pb(px(24.0)).child(
                        Chart::new("bar-interactive", ChartKind::Bar).recharts_ticks(true)
                            .categories(rows.iter().map(|row| row.0.clone()))
                            .series(series)
                            .y_axis(false)
                            .legend(false)
                            // Square bars, `margin={{ left: 12, right: 12 }}`, `tickMargin={8}`.
                            .bar_radius(px(0.0))
                            .inset_x(px(12.0))
                            .tick_margin(px(8.0))
                            // Recharts' `minTickGap={32}` keeps about every fifth day here.
                            .x_label_every(5)
                            .tooltip_title(|day| format!("{day}, 2024").into())
                            .tooltip_width(px(150.0))
                            // The 250px box (`h-[250px]`) less its 30px label band.
                            .height(px(220.0)),
                    ),
                ),
        )
    }
}
