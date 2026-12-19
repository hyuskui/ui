//! crypto-01
//!
//! A swap page with a price chart, on sample data
//! @order 1

use std::{cell::Cell, rc::Rc};

use gpui::{div, prelude::*, px, App, ClickEvent, Context, Entity, FontWeight, Hsla, SharedString, Window};

use crate::icons::{icon, ARROW_UP_DOWN, CHEVRON_DOWN, SETTINGS_2, TRENDING_UP};
use crate::theme::ActiveTheme;
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonStyle, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::chart::{Chart, ChartKind, ChartSeries};
use crate::ui::form::{field, Form, FormExt, Mode, Schema};
use crate::ui::onchain::{
    constant_product_out, convert, format_amount, format_bps, format_units, format_usd_cents, min_received, mul_div,
    parse_units, pow10, price_impact_bps, usd_cents, Address, AmountError,
};
use crate::ui::toast::{toast, Toast, ToastKind, Toaster};

struct Token {
    symbol: &'static str,
    name: &'static str,
    decimals: u8,
    /// Sample USD price, 8 decimals.
    price_e8: u128,
    /// Sample balance in base units.
    balance: u128,
}

/// Sample tokens with their real decimals; prices and balances are made up.
const TOKENS: [Token; 2] = [
    Token { symbol: "ETH", name: "Ether", decimals: 18, price_e8: 300_000_000_000, balance: 1_234_567_890_123_456_789 },
    Token { symbol: "USDC", name: "USD Coin", decimals: 6, price_e8: 100_000_000, balance: 2_500_120_000 },
];
/// The connected sample account: a fake address that belongs to no one.
const ACCOUNT: &str = "0x00000000000000000000000000000000000A11cE";
const POOL_SIDE_USD_E8: u128 = 2_000_000 * 100_000_000;
const POOL_FEE_BPS: u128 = 30;
const SLIPPAGE_BPS: u128 = 50;
/// Sample ETH closes for the chart, in whole dollars: display only, never used for amounts.
const CLOSES: [f64; 14] = [2_812.0, 2_790.0, 2_855.0, 2_901.0, 2_874.0, 2_930.0, 2_968.0, 2_944.0, 2_989.0, 3_021.0, 2_978.0, 3_006.0, 3_047.0, 3_000.0];

#[derive(Clone, Default, Debug, PartialEq)]
struct SwapForm {
    amount: String,
}

fn schema(from: Rc<Cell<usize>>) -> Schema<SwapForm> {
    let rule = move |test: fn(Result<u128, AmountError>, u128) -> bool| {
        let from = from.clone();
        move |v: &SwapForm| {
            let token = &TOKENS[from.get()];
            test(parse_units(&v.amount, token.decimals), token.balance)
        }
    };
    Schema::<SwapForm>::new()
        .refine("amount", rule(|p, _| p != Err(AmountError::Empty) && p != Ok(0)), "Enter an amount")
        .refine("amount", rule(|p, _| p != Err(AmountError::Invalid)), "Enter a valid amount")
        .refine("amount", rule(|p, _| !matches!(p, Err(AmountError::TooManyDecimals { .. }))), "Too many decimal places")
        .refine("amount", rule(|p, _| p != Err(AmountError::Overflow)), "Amount too large")
        .refine("amount", rule(|p, balance| p.map_or(true, |u| u <= balance)), "Insufficient balance")
}

/// Quotes a sample constant-product pool: (amount out, price impact in bps). A real app asks its
/// router and shows that answer.
fn quote(amount_in: u128, from: &Token, to: &Token) -> Option<(u128, u128)> {
    let reserve_in = mul_div(POOL_SIDE_USD_E8, pow10(from.decimals)?, from.price_e8)?;
    let reserve_out = mul_div(POOL_SIDE_USD_E8, pow10(to.decimals)?, to.price_e8)?;
    let out = constant_product_out(amount_in, reserve_in, reserve_out, POOL_FEE_BPS)?;
    let no_fee = constant_product_out(amount_in, reserve_in, reserve_out, 0)?;
    Some((out, price_impact_bps(amount_in, no_fee, reserve_in, reserve_out)?))
}

/// A swap page: header, a swap card and the pair's price. Wire the button to your router.
pub struct Crypto01 {
    from: usize,
    from_cell: Rc<Cell<usize>>,
    /// The form, kept from the last render: keyed state can only be read while rendering, and
    /// event handlers need it too.
    amount_form: Option<Entity<Form<SwapForm>>>,
}

impl Default for Crypto01 {
    fn default() -> Self {
        Self { from: 0, from_cell: Rc::new(Cell::new(0)), amount_form: None }
    }
}

impl Crypto01 {
    fn form(&self, window: &mut Window, cx: &mut Context<Self>) -> Entity<Form<SwapForm>> {
        let from = self.from_cell.clone();
        window.use_keyed_state("crypto-01-form", cx, |_, _| Form::new(SwapForm::default()).schema(schema(from)).mode(Mode::OnChange))
    }
}

impl Render for Crypto01 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.from_cell.set(self.from);
        let form = self.form(window, cx);
        self.amount_form = Some(form.clone());
        let input = form.input(field!(amount), window, cx, |input| input.placeholder("0").bare().font_size(px(28.0)));
        let theme = cx.theme().clone();
        let (from, to) = (&TOKENS[self.from], &TOKENS[1 - self.from]);
        let f = form.read(cx);
        let parsed = parse_units(&f.values().amount, from.decimals);
        let amount_in = parsed.unwrap_or(0);
        let quote = (amount_in > 0).then(|| quote(amount_in, from, to)).flatten();
        let problem: Option<SharedString> = match parsed {
            Err(AmountError::Empty) | Ok(0) => Some("Enter an amount".into()),
            Ok(units) if units > from.balance => Some(format!("Insufficient {} balance", from.symbol).into()),
            _ => f.error("amount"),
        };

        let header = div()
            .h(px(56.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .px_6()
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_6()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .size(px(28.0))
                                    .rounded(theme.radius)
                                    .bg(theme.primary)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.primary_foreground)
                                    .child("S"),
                            )
                            .child(div().font_weight(FontWeight::SEMIBOLD).child("Sample Exchange")),
                    )
                    .child(nav("Swap", true, &theme))
                    .child(nav("Pool", false, &theme))
                    .child(nav("Portfolio", false, &theme)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("network", "Mainnet").style(ButtonStyle::NewYork)
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .leading(Avatar::new("M").size(AvatarSize::Custom(px(16.0))))
                            .trailing(icon(CHEVRON_DOWN).size(px(12.0)).text_color(theme.muted_foreground)),
                    )
                    .child(
                        Button::new("account", Address::parse(ACCOUNT).map(|a| a.short()).unwrap_or_default()).style(ButtonStyle::NewYork)
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm),
                    ),
            );

        let max = {
            let form = form.clone();
            let (balance, decimals) = (from.balance, from.decimals);
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                let amount = format_units(balance, decimals);
                form.update(cx, |form, cx| form.set_value(&field!(amount), amount, window, cx));
            }
        };
        let out = quote.map_or(0, |(out, _)| out);
        let pay = panel(
            "You pay",
            div().flex_1().min_w_0().child(input).into_any_element(),
            from,
            usd_cents(amount_in, from.decimals, from.price_e8).unwrap_or(0),
            Some(Button::new("max", "Max").style(ButtonStyle::NewYork).variant(ButtonVariant::Ghost).size(ButtonSize::Xs).on_click(max).into_any_element()),
            &theme,
        );
        let receive = panel(
            "You receive",
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(28.0))
                .truncate()
                .text_color(if out == 0 { theme.muted_foreground } else { theme.foreground })
                .child(format_amount(out, to.decimals, 6))
                .into_any_element(),
            to,
            usd_cents(out, to.decimals, to.price_e8).unwrap_or(0),
            None,
            &theme,
        );
        // On the gap between the two boxes, painted after both so neither covers it.
        let flip = div().absolute().top(px(-4.0)).left_0().right_0().h_0().flex().justify_center().child(
            div()
                .id("flip")
                .absolute()
                .top(px(-20.0))
                .size(px(40.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme.radius)
                .border_4()
                .border_color(theme.card)
                .bg(theme.muted)
                .cursor_pointer()
                .hover(|style| style.bg(theme.accent))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.from = 1 - this.from;
                    this.from_cell.set(this.from);
                    // The same text can be valid for one token and not the other.
                    if let Some(form) = this.amount_form.clone() {
                        form.update(cx, |form, cx| {
                            if !form.values().amount.is_empty() {
                                let _ = form.trigger("amount", cx);
                            }
                        });
                    }
                    cx.notify();
                }))
                .child(icon(ARROW_UP_DOWN).size(px(16.0)).text_color(theme.foreground)),
        );
        let one = pow10(from.decimals).unwrap_or(1);
        let rate = convert(one, from.decimals, from.price_e8, to.decimals, to.price_e8).unwrap_or(0);
        let detail = |label: &'static str, value: String, color: Hsla| {
            div()
                .flex()
                .justify_between()
                .text_xs()
                .child(div().text_color(theme.muted_foreground).child(label))
                .child(div().text_color(color).child(value))
        };
        let details = quote.map(|(out, impact)| {
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .px_1()
                .child(detail("Rate", format!("1 {} = {} {}", from.symbol, format_amount(rate, to.decimals, 6), to.symbol), theme.foreground))
                .child(detail(
                    "Price impact",
                    if impact == 0 { "<0.01%".into() } else { format_bps(impact) },
                    if impact > 300 { theme.destructive } else { theme.foreground },
                ))
                .child(detail(
                    "Minimum received",
                    format!("{} {}", format_amount(min_received(out, SLIPPAGE_BPS).unwrap_or(0), to.decimals, 6), to.symbol),
                    theme.foreground,
                ))
                .child(detail("Max slippage", format_bps(SLIPPAGE_BPS), theme.foreground))
        });

        let swap_card = div()
            .w(px(420.0))
            .flex_none()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded(theme.radius * 2.0)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child("Swap"))
                    .child(
                        Button::new("settings", "").style(ButtonStyle::NewYork)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .icon_only()
                            .leading(icon(SETTINGS_2).size(px(16.0)).text_color(theme.muted_foreground)),
                    ),
            )
            .child(div().flex().flex_col().gap_2().child(pay).child(div().relative().child(receive).child(flip)))
            .children(details)
            .child(
                div().flex().flex_col().child(
                    Button::new("swap", problem.clone().unwrap_or_else(|| "Swap".into())).style(ButtonStyle::NewYork)
                        .size(ButtonSize::Lg)
                        .disabled(problem.is_some())
                        .on_click({
                            let summary = quote.map(|(out, _)| {
                                format!(
                                    "{} {} for at least {} {}",
                                    format_units(amount_in, from.decimals),
                                    from.symbol,
                                    format_units(min_received(out, SLIPPAGE_BPS).unwrap_or(0), to.decimals),
                                    to.symbol
                                )
                            });
                            move |_, _, cx| {
                                if let Some(summary) = &summary {
                                    toast(Toast::new("Swap submitted").kind(ToastKind::Success).description(summary.clone()), cx);
                                }
                            }
                        }),
                ),
            );

        let market = div().w(px(440.0)).flex_none().child(
            Card::new()
                .title("ETH / USD")
                .description("Last 14 days \u{00b7} sample prices")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .items_end()
                                .gap_2()
                                .child(div().text_3xl().font_weight(FontWeight::SEMIBOLD).child(format_usd_cents(TOKENS[0].price_e8 / 1_000_000)))
                                .child(
                                    Badge::new("+6.68%")
                                        .variant(BadgeVariant::Secondary)
                                        .leading(icon(TRENDING_UP).size(px(12.0)).text_color(theme.secondary_foreground)),
                                ),
                        )
                        .child(
                            Chart::new("eth-price", ChartKind::Area)
                                .categories((1..=CLOSES.len()).map(|day| format!("Nov {}", day + 16)))
                                .series(ChartSeries::new("ETH", CLOSES))
                                .height(px(200.0))
                                .y_axis(false)
                                .legend(false)
                                .gradient(true)
                                .format(|value| format!("${value:.0}").into()),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_4()
                                .child(stat("24h volume", "$48.2M", &theme))
                                .child(stat("Pool depth", "$4.0M", &theme))
                                .child(stat("Fee tier", &format_bps(POOL_FEE_BPS), &theme)),
                        ),
                ),
        );

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(header)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_8()
                    .p_8()
                    .child(swap_card)
                    .child(market),
            )
            .child(Toaster::new())
    }
}

fn nav(label: &'static str, active: bool, theme: &crate::theme::Theme) -> impl IntoElement {
    div()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(if active { theme.foreground } else { theme.muted_foreground })
        .child(label)
}

fn stat(label: &'static str, value: &str, theme: &crate::theme::Theme) -> impl IntoElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .child(div().text_xs().text_color(theme.muted_foreground).child(label))
        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(value.to_string()))
}

/// One side of the swap: label, amount, token, and a line with value and balance.
fn panel(
    label: &'static str,
    amount: gpui::AnyElement,
    token: &Token,
    cents: u128,
    max: Option<gpui::AnyElement>,
    theme: &crate::theme::Theme,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .rounded_lg()
        .bg(theme.muted)
        .child(div().text_xs().text_color(theme.muted_foreground).child(label))
        .child(
            div().flex().items_center().gap_3().h(px(44.0)).child(amount).child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .pl_1()
                    .pr_3()
                    .py_1()
                    .rounded_full()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.background)
                    .child(Avatar::new(SharedString::from(token.symbol[..1].to_string())).size(AvatarSize::Custom(px(22.0))))
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(token.symbol)),
            ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(format_usd_cents(cents))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(format!("{} {} \u{00b7} {}", format_amount(token.balance, token.decimals, 4), token.symbol, token.name))
                        .children(max),
                ),
        )
}
