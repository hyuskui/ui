//! crypto-02
//!
//! A portfolio dashboard with holdings, value history, a lending position and activity, on sample data
//! @order 2

use gpui::{div, prelude::*, px, relative, AnyElement, Context, FontWeight, Hsla, SharedString, Window};

use crate::icons::{icon, ARROW_DOWN, ARROW_UP_DOWN, ARROW_UP_RIGHT, COPY, TRENDING_DOWN, TRENDING_UP};
use crate::theme::{ActiveTheme, Theme};
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonStyle, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::chart::{Chart, ChartKind, ChartSeries};
use crate::ui::onchain::{
    format_amount, format_bps, format_health_factor, format_usd_cents, health_factor_bps, mul_div, usd_cents, Address, BPS,
};
use crate::ui::table::{Table, TableColumn};

struct Holding {
    symbol: &'static str,
    name: &'static str,
    decimals: u8,
    balance: u128,
    /// Sample USD price, 8 decimals.
    price_e8: u128,
    /// 24h change in bps.
    change_bps: i64,
}

impl Holding {
    fn cents(&self) -> u128 {
        usd_cents(self.balance, self.decimals, self.price_e8).unwrap_or(0)
    }
}

/// Sample holdings, prices and history. The account is a fake address that belongs to no one.
const ACCOUNT: &str = "0x00000000000000000000000000000000000A11cE";
const HOLDINGS: [Holding; 4] = [
    Holding { symbol: "ETH", name: "Ether", decimals: 18, balance: 4_234_567_890_123_456_789, price_e8: 300_000_000_000, change_bps: 214 },
    Holding { symbol: "WBTC", name: "Wrapped Bitcoin", decimals: 8, balance: 14_210_337, price_e8: 6_000_000_000_000, change_bps: -87 },
    Holding { symbol: "USDC", name: "USD Coin", decimals: 6, balance: 6_500_120_000, price_e8: 100_000_000, change_bps: 1 },
    Holding { symbol: "DAI", name: "Dai Stablecoin", decimals: 18, balance: 2_820_500_000_000_000_000_000, price_e8: 99_980_000, change_bps: -2 },
];
/// Net worth by day in whole dollars, for the chart only.
const HISTORY: [f64; 15] = [
    30_120.0, 30_480.0, 29_910.0, 30_260.0, 31_050.0, 30_870.0, 31_420.0, 31_980.0, 31_610.0, 32_240.0, 32_700.0, 32_380.0,
    33_150.0, 33_420.0, 33_871.0,
];
/// A sample lending position: collateral and debt in cents, threshold in bps.
const LENDING_COLLATERAL_CENTS: u128 = 1_500_000;
const LENDING_THRESHOLD_BPS: u128 = 8_250;
const LENDING_DEBT_CENTS: u128 = 600_000;

const ACTIVITY: [(&[u8], &str, &str, &str); 4] = [
    (ARROW_UP_DOWN, "Swapped 1 ETH for 2,991 USDC", "Today, 14:32", "Pending"),
    (ARROW_UP_RIGHT, "Sent 250 USDC to 0x0000\u{2026}0B0b", "Today, 11:05", ""),
    (ARROW_DOWN, "Received 0.05 WBTC", "Yesterday, 18:02", ""),
    (ARROW_UP_DOWN, "Swapped 2 ETH for USDC", "Yesterday, 09:47", "Failed"),
];

/// A portfolio dashboard. Feed it the account's balances, prices and history from your indexer.
#[derive(Default)]
pub struct Crypto02;

impl Render for Crypto02 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let total: u128 = HOLDINGS.iter().map(Holding::cents).sum();
        // The day's change in cents, from each holding's price change: value * bps / (1 + bps).
        let change_cents: i128 = HOLDINGS
            .iter()
            .map(|h| {
                let before = mul_div(h.cents(), BPS, (BPS as i128 + h.change_bps as i128) as u128).unwrap_or(0);
                h.cents() as i128 - before as i128
            })
            .sum();
        let change_bps = if total == 0 { 0 } else { change_cents * BPS as i128 / (total as i128 - change_cents) };
        let hf = health_factor_bps(LENDING_COLLATERAL_CENTS, LENDING_THRESHOLD_BPS, LENDING_DEBT_CENTS);
        let address = Address::parse(ACCOUNT).ok();

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(Avatar::new("A").size(AvatarSize::Lg))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child("alice.eth"))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .text_xs()
                                    .font_family("Geist Mono")
                                    .text_color(theme.muted_foreground)
                                    .child(address.map(|a| a.short()).unwrap_or_default())
                                    .child(icon(COPY).size(px(12.0)).text_color(theme.muted_foreground)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Badge::new("Sample data").variant(BadgeVariant::Outline))
                    .child(Button::new("send", "Send").style(ButtonStyle::NewYork).variant(ButtonVariant::Outline).size(ButtonSize::Sm))
                    .child(Button::new("receive", "Receive").style(ButtonStyle::NewYork).size(ButtonSize::Sm)),
            );

        let up = change_cents >= 0;
        let stats = div()
            .flex()
            .gap_4()
            .child(stat_card(
                "Net worth",
                format_usd_cents(total),
                signed(change_bps, "today"),
                if up { theme.muted_foreground } else { theme.destructive },
                &theme,
            ))
            .child(stat_card(
                "Change today",
                format!("{}{}", if up { "+" } else { "\u{2212}" }, format_usd_cents(change_cents.unsigned_abs())),
                format!("Across {} assets", HOLDINGS.len()),
                theme.muted_foreground,
                &theme,
            ))
            .child(stat_card(
                "Lending",
                format!("{} borrowed", format_usd_cents(LENDING_DEBT_CENTS)),
                format!("Against {} supplied", format_usd_cents(LENDING_COLLATERAL_CENTS)),
                theme.muted_foreground,
                &theme,
            ))
            .child(stat_card(
                "Health factor",
                format_health_factor(hf),
                "Liquidation below 1.00".into(),
                theme.muted_foreground,
                &theme,
            ));

        let chart = Card::new()
            .title("Net worth")
            .description("Last 15 days \u{00b7} sample history")
            .child(
                Chart::new("net-worth", ChartKind::Area)
                    .categories((0..HISTORY.len()).map(|ix| format!("Nov {}", 16 + ix)))
                    .series(ChartSeries::new("Net worth", HISTORY))
                    .height(px(120.0))
                    .y_axis(false)
                    .legend(false)
                    .gradient(true)
                    .format(|value| format!("${value:.0}").into()),
            );

        let table = HOLDINGS.iter().fold(
            Table::new()
                .id("holdings")
                .column(TableColumn::new("Asset"))
                .column(TableColumn::new("Balance").align_end())
                .column(TableColumn::new("Value").width(px(110.0)).align_end())
                .column(TableColumn::new("24h").width(px(80.0)).align_end()),
            |table, h| {
                let cells: [AnyElement; 4] = [
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(Avatar::new(SharedString::from(h.symbol[..1].to_string())).size(AvatarSize::Custom(px(22.0))))
                        .child(div().font_weight(FontWeight::MEDIUM).child(h.symbol))
                        .child(div().text_color(theme.muted_foreground).child(h.name))
                        .into_any_element(),
                    div().child(format_amount(h.balance, h.decimals, 4)).into_any_element(),
                    div().font_weight(FontWeight::MEDIUM).child(format_usd_cents(h.cents())).into_any_element(),
                    div()
                        .text_color(if h.change_bps < 0 { theme.destructive } else { theme.muted_foreground })
                        .child(signed(h.change_bps as i128, ""))
                        .into_any_element(),
                ];
                table.row(cells)
            },
        );

        let allocation = HOLDINGS.iter().map(|h| {
            let share = mul_div(h.cents(), BPS, total).unwrap_or(0);
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .text_xs()
                        .child(div().font_weight(FontWeight::MEDIUM).child(h.symbol))
                        .child(div().text_color(theme.muted_foreground).child(format_bps(share))),
                )
                .child(
                    div()
                        .h(px(6.0))
                        .rounded_full()
                        .bg(theme.muted)
                        .child(div().h_full().w(relative(share as f32 / BPS as f32)).rounded_full().bg(theme.foreground)),
                )
        });

        let activity = ACTIVITY.iter().map(|(glyph, title, time, status)| {
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex_none()
                        .size(px(28.0))
                        .rounded_full()
                        .bg(theme.muted)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(glyph).size(px(12.0)).text_color(theme.foreground)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().text_sm().truncate().child(*title))
                        .child(div().text_xs().text_color(theme.muted_foreground).child(*time)),
                )
                .when(!status.is_empty(), |this| {
                    this.child(Badge::new(*status).variant(if *status == "Failed" {
                        BadgeVariant::Destructive
                    } else {
                        BadgeVariant::Outline
                    }))
                })
        });

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(header)
            .child(stats)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(chart)
                            .child(
                                div()
                                    .rounded(theme.radius * 1.5)
                                    .border_1()
                                    .border_color(theme.border)
                                    .px_2()
                                    .child(table),
                            ),
                    )
                    .child(
                        div()
                            .w(px(340.0))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(Card::new().title("Allocation").child(div().flex().flex_col().gap_3().children(allocation)))
                            .child(Card::new().title("Activity").child(div().flex().flex_col().gap_3().children(activity))),
                    ),
            )
    }
}

fn signed(bps: i128, suffix: &str) -> String {
    let sign = if bps < 0 { "\u{2212}" } else { "+" };
    let text = format!("{sign}{}", format_bps(bps.unsigned_abs()));
    if suffix.is_empty() { text } else { format!("{text} {suffix}") }
}

fn stat_card(label: &'static str, value: String, sub: String, sub_color: Hsla, theme: &Theme) -> impl IntoElement {
    let trend = sub.starts_with('+') || sub.starts_with('\u{2212}');
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_1()
        .px_4()
        .py_3()
        .rounded(theme.radius * 1.5)
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .child(div().text_xs().text_color(theme.muted_foreground).child(label))
        .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).truncate().child(value))
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_xs()
                .text_color(sub_color)
                .when(trend, |this| {
                    this.child(
                        icon(if sub.starts_with('+') { TRENDING_UP } else { TRENDING_DOWN })
                            .size(px(12.0))
                            .text_color(sub_color),
                    )
                })
                .child(sub),
        )
}
