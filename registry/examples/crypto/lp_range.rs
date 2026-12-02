//! LP Position Range
//!
//! A concentrated-liquidity range: min and max price over a histogram of the pool's liquidity,
//! with the current price marked. The position earns fees only while the price is inside its
//! range, so the card says when it is in range and when it isn't.
//! @order 14
//! @height 560

use gpui::{div, prelude::*, px, relative, Context, FontWeight, Window};

use crate::icons::{icon, MINUS, PLUS};
use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonStyle, ButtonVariant};
use crate::ui::onchain::{format_bps, format_usd_cents};
use crate::ui::slider::Slider;

/// Prices are USD cents per ETH in steps of $50, from $2,000 to $4,000: integers, so a bucket
/// edge is exact.
const LOW_CENTS: u128 = 200_000;
const STEP_CENTS: u128 = 5_000;
const BUCKETS: usize = 40;

/// Sample liquidity per bucket, highest near the price the pool has traded at most.
const LIQUIDITY: [u32; BUCKETS] = [
    4, 5, 6, 6, 8, 9, 11, 13, 16, 18, 22, 27, 33, 41, 52, 64, 78, 90, 97, 100, 96, 88, 76, 63, 51, 42, 34, 28, 23,
    19, 15, 13, 11, 9, 8, 7, 6, 5, 4, 4,
];

/// The sample pool's price steps through these: inside the default range, above it, below it.
const PRICES_CENTS: [u128; 3] = [300_000, 372_500, 227_500];
/// The pair's base token is the one priced; the quote token is what it's priced in.
const BASE: &str = "ETH";
const QUOTE: &str = "USDC";
const FEE_TIER_BPS: u128 = 30;

pub struct LpRangePattern {
    /// Bucket edges, 0..=BUCKETS.
    min: usize,
    max: usize,
    price: usize,
}

impl Default for LpRangePattern {
    fn default() -> Self {
        Self { min: 12, max: 28, price: 0 }
    }
}

fn edge_cents(edge: usize) -> u128 {
    LOW_CENTS + STEP_CENTS * edge as u128
}

impl Render for LpRangePattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (min_cents, max_cents) = (edge_cents(self.min), edge_cents(self.max));
        let price = PRICES_CENTS[self.price];
        // A price on either bound counts as in range. Outside it the position holds one token
        // only: below the range all base (it sells as the price rises into the range), above it
        // all quote.
        let below = price < min_cents;
        let above = price > max_cents;
        let in_range = !below && !above;
        // Inside the range, liquidity below the price is held as the quote token and liquidity
        // above it as the base token, so the bars take those tokens' colors.
        let palette = crate::ui::chart::palette(cx);
        let (base_color, quote_color) = (palette[0], palette[3]);
        let price_edge = (price - LOW_CENTS) / STEP_CENTS;
        // What the position holds: quote for the part of the range below the price, base for the
        // part above. A price on a bound is in range with one token only.
        let holds_quote = (self.min as u128) < price_edge;
        let holds_base = (self.max as u128) > price_edge;
        let price_fraction = (price - LOW_CENTS) as f32 / (STEP_CENTS * BUCKETS as u128) as f32;
        let tallest = LIQUIDITY.iter().copied().max().unwrap_or(1).max(1) as f32;

        let bars = LIQUIDITY.iter().enumerate().map(|(ix, &liquidity)| {
            let inside = ix >= self.min && ix < self.max;
            let color = if !inside {
                theme.muted_foreground.opacity(0.3)
            } else if (ix as u128) < price_edge {
                quote_color
            } else {
                base_color
            };
            div().flex_1().h(relative(liquidity as f32 / tallest)).rounded_t(px(2.0)).bg(color)
        });

        let histogram = div()
            .relative()
            .h(px(140.0))
            .flex()
            .items_end()
            .gap(px(2.0))
            .children(bars)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(relative(price_fraction))
                    .w(px(2.0))
                    .bg(theme.foreground),
            );
        let swatch = |color: gpui::Hsla, label: String| {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(div().size(px(8.0)).rounded(px(2.0)).bg(color))
                .child(label)
        };
        let legend = div()
            .flex()
            .gap_4()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(swatch(quote_color, format!("{QUOTE}, below the price")))
            .child(swatch(base_color, format!("{BASE}, above the price")));

        let stepper = |id: &'static str, label: &'static str, cents: u128, edge: usize, is_min: bool| {
            let (lo, hi) = if is_min { (0, self.max - 1) } else { (self.min + 1, BUCKETS) };
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .p_3()
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .child(div().text_xs().text_color(theme.muted_foreground).child(label))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            Button::new((id, 0usize), "").style(ButtonStyle::NewYork)
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Xs)
                                .icon_only()
                                .disabled(edge <= lo)
                                .leading(icon(MINUS).size(px(12.0)).text_color(theme.foreground))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let edge = if is_min { &mut this.min } else { &mut this.max };
                                    *edge = edge.saturating_sub(1).max(lo);
                                    cx.notify();
                                })),
                        )
                        .child(div().w(px(84.0)).text_center().text_base().font_weight(FontWeight::SEMIBOLD).child(format_usd_cents(cents)))
                        .child(
                            Button::new((id, 1usize), "").style(ButtonStyle::NewYork)
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Xs)
                                .icon_only()
                                .disabled(edge >= hi)
                                .leading(icon(PLUS).size(px(12.0)).text_color(theme.foreground))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let edge = if is_min { &mut this.min } else { &mut this.max };
                                    *edge = (*edge + 1).min(hi);
                                    cx.notify();
                                })),
                        ),
                )
                .child(div().text_xs().text_color(theme.muted_foreground).child(format!("{QUOTE} per {BASE}")))
        };

        div()
            .w(px(440.0))
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .rounded(theme.radius * 1.5)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child(format!("{BASE} / {QUOTE}")))
                            .child(div().text_xs().text_color(theme.muted_foreground).child(format!(
                                "Base {BASE} \u{00b7} Quote {QUOTE} \u{00b7} {} fee tier",
                                format_bps(FEE_TIER_BPS)
                            ))),
                    )
                    // Whether the position earns, then which tokens it holds. Holding one token is
                    // a normal single-sided position, not an error.
                    .child(
                        div()
                            .flex()
                            .gap_1p5()
                            .child(if in_range {
                                Badge::new("In range").variant(BadgeVariant::Secondary)
                            } else {
                                Badge::new("Out of range").variant(BadgeVariant::Outline)
                            })
                            .child(
                                Badge::new(match (holds_base, holds_quote) {
                                    (true, false) => format!("{BASE} only"),
                                    (false, true) => format!("{QUOTE} only"),
                                    _ => format!("{BASE} + {QUOTE}"),
                                })
                                .variant(BadgeVariant::Outline),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_xs()
                    .child(div().text_color(theme.muted_foreground).child("Current price"))
                    .child(div().font_weight(FontWeight::MEDIUM).child(format!("{} {QUOTE} per {BASE}", format_usd_cents(price)))),
            )
            .child(histogram)
            .child(legend)
            .child(
                Slider::new("range", self.min as f32)
                    .values([self.min as f32, self.max as f32])
                    .min(0.0)
                    .max(BUCKETS as f32)
                    .step(1.0)
                    .on_values_change(cx.listener(|this, values: &Vec<f32>, _, cx| {
                        if let [min, max] = values[..] {
                            // Keep at least one bucket between the bounds.
                            let (min, max) = (min.round() as usize, max.round() as usize);
                            if min < max {
                                this.min = min;
                                this.max = max.min(BUCKETS);
                                cx.notify();
                            }
                        }
                    })),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(stepper("min", "Min price", min_cents, self.min, true))
                    .child(stepper("max", "Max price", max_cents, self.max, false)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .gap_3()
                    .child(div().flex_1().child(match (in_range, holds_base, holds_quote) {
                        (true, true, true) => format!("Earning fees. You deposit both {BASE} and {QUOTE}."),
                        (true, true, false) => format!("Earning fees. You deposit {BASE} only."),
                        (true, _, _) => format!("Earning fees. You deposit {QUOTE} only."),
                        _ if below => format!("Below range, not earning fees. You deposit {BASE} only."),
                        _ => format!("Above range, not earning fees. You deposit {QUOTE} only."),
                    }))
                    .child(
                        Button::new("move", "Move price").style(ButtonStyle::NewYork)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.price = (this.price + 1) % PRICES_CENTS.len();
                                cx.notify();
                            })),
                    ),
            )
    }
}
