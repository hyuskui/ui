use gpui::{div, prelude::*, px, rgb, Context, FontWeight, Hsla, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::chart::{Chart, ChartKind, ChartSeries};

/// April 2024: the day and its desktop and mobile visits.
const VISITS: [(u32, f64, f64); 30] = [
    (1, 222.0, 150.0), (2, 97.0, 180.0), (3, 167.0, 120.0), (4, 242.0, 260.0), (5, 373.0, 290.0),
    (6, 301.0, 340.0), (7, 245.0, 180.0), (8, 409.0, 320.0), (9, 59.0, 110.0), (10, 261.0, 190.0),
    (11, 327.0, 350.0), (12, 292.0, 210.0), (13, 342.0, 380.0), (14, 137.0, 220.0), (15, 120.0, 170.0),
    (16, 138.0, 190.0), (17, 446.0, 360.0), (18, 364.0, 410.0), (19, 243.0, 180.0), (20, 89.0, 150.0),
    (21, 137.0, 200.0), (22, 224.0, 170.0), (23, 138.0, 230.0), (24, 387.0, 290.0), (25, 215.0, 250.0),
    (26, 75.0, 130.0), (27, 383.0, 420.0), (28, 122.0, 180.0), (29, 315.0, 240.0), (30, 454.0, 380.0),
];

/// The docs page's chart colors: desktop is `--chart-2`, mobile `--chart-1`.
fn colors() -> [Hsla; 2] {
    [rgb(0x2b7fff).into(), rgb(0x8ec5ff).into()]
}

/// 7324 as "7,324".
fn with_commas(value: f64) -> String {
    let digits = format!("{value:.0}");
    let mut out = String::new();
    for (ix, digit) in digits.chars().enumerate() {
        if ix > 0 && (digits.len() - ix) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// shadcn's interactive bar chart: the header's two totals pick which device the bars show.
#[derive(Default)]
pub struct ChartDemo {
    mobile: bool,
}

impl Render for ChartDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let totals = [
            ("Desktop", VISITS.iter().map(|row| row.1).sum::<f64>()),
            ("Mobile", VISITS.iter().map(|row| row.2).sum::<f64>()),
        ];

        let tab = |ix: usize, cx: &mut Context<Self>| {
            let (label, total) = totals[ix];
            div()
                .id(("device", ix))
                .flex()
                .flex_col()
                .justify_center()
                .gap_1()
                .px(px(32.0))
                .py(px(24.0))
                .border_l_1()
                .border_color(theme.border)
                .cursor_pointer()
                .when(self.mobile == (ix == 1), |this| this.bg(theme.muted.opacity(0.5)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.mobile = ix == 1;
                    cx.notify();
                }))
                .child(div().text_xs().line_height(px(16.0)).text_color(theme.muted_foreground).child(label))
                .child(
                    div()
                        .text_size(px(30.0))
                        .line_height(px(30.0))
                        .font_weight(FontWeight::BOLD)
                        .child(with_commas(total)),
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
                    .gap_1()
                    .px_6()
                    .child(
                        div()
                            .text_size(px(15.0))
                            .line_height(px(15.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Bar Chart - Interactive"),
                    )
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

        let pick = |row: &(u32, f64, f64)| if self.mobile { row.2 } else { row.1 };
        let chart = Chart::new("chart-demo", ChartKind::Bar)
            .categories(VISITS.iter().map(|row| SharedString::from(format!("Apr {}", row.0))))
            // The tooltip names the series by the config's `views` key.
            .series(ChartSeries::new("Page Views", VISITS.iter().map(pick)).color(colors()[usize::from(self.mobile)]))
            .y_axis(false)
            .legend(false)
            .bar_radius(px(0.0))
            .recharts_ticks(true)
            .x_label_every(4)
            .tooltip_title(|day| format!("{day}, 2024").into())
            .format(|value| with_commas(value).into())
            .height(px(220.0));

        // The docs preview drops the card's border and shadow and lets it fill the frame.
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_6()
            .pb_4()
            .rounded(theme.radius_xl())
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .overflow_hidden()
            .child(header)
            // `margin={{ left: 12, right: 12 }}` inside the content's 24px padding. Recharts'
            // x-axis band is 30px; ours is 24, so 6px more below.
            .child(div().p_6().child(div().px(px(12.0)).pb(px(6.0)).child(chart)))
    }
}
