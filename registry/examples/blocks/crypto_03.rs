//! crypto-03
//!
//! A staking page with APY, rewards history and a stake and unstake card, on sample data
//! @order 3

use std::{cell::Cell, rc::Rc};

use gpui::{div, prelude::*, px, App, ClickEvent, Context, Entity, FontWeight, SharedString, Window};

use crate::icons::{icon, INFO, LOCK};
use crate::theme::{ActiveTheme, Theme};
use crate::ui::avatar::{Avatar, AvatarSize};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonStyle, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::chart::{Chart, ChartKind, ChartSeries};
use crate::ui::form::{field, Form, FormExt, Mode, Schema};
use crate::ui::input_group::InputGroup;
use crate::ui::onchain::{
    format_amount, format_bps, format_units, format_usd_cents, parse_units, preview_deposit, preview_redeem,
    preview_withdraw, usd_cents, AmountError, BPS,
};
use crate::ui::tabs::Tabs;
use crate::ui::toast::{toast, Toast, ToastKind, Toaster};

/// Sample staking pool. ETH and the receipt token both have 18 decimals.
const DECIMALS: u8 = 18;
const ETH_PRICE_E8: u128 = 300_000_000_000;
const APY_BPS: u128 = 382;
const TOTAL_ASSETS: u128 = 84_250_000_000_000_000_000_000;
const TOTAL_SHARES: u128 = 80_100_000_000_000_000_000_000;
const WALLET: u128 = 4_234_567_890_123_456_789;
const STAKED_SHARES: u128 = 12_000_000_000_000_000_000;
const REWARDS: u128 = 41_250_000_000_000_000;
/// Weekly rewards in milli-ETH, for the chart only.
const WEEKLY: [f64; 8] = [4.1, 4.3, 4.0, 4.6, 4.4, 4.8, 4.7, 5.1];

const STAKE: usize = 0;

#[derive(Clone, Default, Debug, PartialEq)]
struct StakeForm {
    amount: String,
}

fn limit(tab: usize) -> u128 {
    if tab == STAKE { WALLET } else { preview_redeem(STAKED_SHARES, TOTAL_ASSETS, TOTAL_SHARES).unwrap_or(0) }
}

fn schema(tab: Rc<Cell<usize>>) -> Schema<StakeForm> {
    let rule = move |test: fn(Result<u128, AmountError>, u128) -> bool| {
        let tab = tab.clone();
        move |v: &StakeForm| test(parse_units(&v.amount, DECIMALS), limit(tab.get()))
    };
    Schema::<StakeForm>::new()
        .refine("amount", rule(|p, _| p != Err(AmountError::Empty) && p != Ok(0)), "Enter an amount.")
        .refine("amount", rule(|p, _| p != Err(AmountError::Invalid)), "Use digits and one decimal point.")
        .refine("amount", rule(|p, _| !matches!(p, Err(AmountError::TooManyDecimals { .. }))), "ETH has 18 decimal places.")
        .refine("amount", rule(|p, _| p != Err(AmountError::Overflow)), "Amount is too large.")
        .refine("amount", rule(|p, limit| p.map_or(true, |u| u <= limit)), "More than you have.")
}

/// A staking page. The host sends stake, unstake and claim transactions from the handlers.
pub struct Crypto03 {
    tab: usize,
    tab_cell: Rc<Cell<usize>>,
    /// The form, kept from the last render: keyed state can only be read while rendering, and
    /// event handlers need it too.
    amount_form: Option<Entity<Form<StakeForm>>>,
    claimed: bool,
}

impl Default for Crypto03 {
    fn default() -> Self {
        Self { tab: STAKE, tab_cell: Rc::new(Cell::new(STAKE)), amount_form: None, claimed: false }
    }
}

impl Crypto03 {
    fn form(&self, window: &mut Window, cx: &mut Context<Self>) -> Entity<Form<StakeForm>> {
        let tab = self.tab_cell.clone();
        window.use_keyed_state("crypto-03-form", cx, |_, _| Form::new(StakeForm::default()).schema(schema(tab)).mode(Mode::OnChange))
    }
}

impl Render for Crypto03 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tab_cell.set(self.tab);
        let form = self.form(window, cx);
        self.amount_form = Some(form.clone());
        let input = form.input(field!(amount), window, cx, |input| input.placeholder("0.0").bare().font_size(px(20.0)));
        let theme = cx.theme().clone();
        let f = form.read(cx);
        let staking = self.tab == STAKE;
        let limit = limit(self.tab);
        let units = parse_units(&f.values().amount, DECIMALS).ok().filter(|&u| u > 0);
        let shares = units.and_then(|u| {
            if staking { preview_deposit(u, TOTAL_ASSETS, TOTAL_SHARES) } else { preview_withdraw(u, TOTAL_ASSETS, TOTAL_SHARES) }
        });
        let staked = preview_redeem(STAKED_SHARES, TOTAL_ASSETS, TOTAL_SHARES).unwrap_or(0);
        let rate = preview_redeem(10u128.pow(DECIMALS as u32), TOTAL_ASSETS, TOTAL_SHARES).unwrap_or(0);
        let rewards = if self.claimed { 0 } else { REWARDS };
        let usd = |wei: u128| format_usd_cents(usd_cents(wei, DECIMALS, ETH_PRICE_E8).unwrap_or(0));

        let hero = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(Avatar::new("E").size(AvatarSize::Lg))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_2xl().font_weight(FontWeight::SEMIBOLD).child("Stake ETH"))
                            .child(div().text_sm().text_color(theme.muted_foreground).child("Earn rewards on ETH and receive stSMPL, a receipt token you can unstake.")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_4()
                    .child(stat("APY", format_bps(APY_BPS), "Variable, sample".into(), &theme))
                    .child(stat("Total staked", format!("{} ETH", format_amount(TOTAL_ASSETS, DECIMALS, 0)), usd(TOTAL_ASSETS), &theme))
                    .child(stat("Your stake", format!("{} ETH", format_amount(staked, DECIMALS, 4)), usd(staked), &theme)),
            );

        let chart = Card::new().title("Your weekly rewards").description("Sample history, in milli-ETH").child(
            Chart::new("rewards", ChartKind::Bar)
                .categories((1..=WEEKLY.len()).map(|week| format!("W{week}")))
                .series(ChartSeries::new("Rewards", WEEKLY))
                .height(px(170.0))
                .y_axis(false)
                .legend(false)
                .format(|value| format!("{value:.1} mETH").into()),
        );

        let claim = div()
            .flex()
            .items_center()
            .justify_between()
            .p_4()
            .rounded(theme.radius * 1.5)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(div().text_xs().text_color(theme.muted_foreground).child("Unclaimed rewards"))
                    .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(format!("{} ETH", format_amount(rewards, DECIMALS, 6))))
                    .child(div().text_xs().text_color(theme.muted_foreground).child(usd(rewards))),
            )
            .child(
                Button::new("claim", if self.claimed { "Claimed" } else { "Claim" }).style(ButtonStyle::NewYork)
                    .variant(ButtonVariant::Outline)
                    .disabled(self.claimed)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.claimed = true;
                        toast(Toast::new("Rewards claimed").kind(ToastKind::Success).description("Sample claim"), cx);
                        cx.notify();
                    })),
            );

        let max = {
            let form = form.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                let amount = format_units(limit, DECIMALS);
                form.update(cx, |form, cx| form.set_value(&field!(amount), amount, window, cx));
            }
        };
        let row = |label: &'static str, value: String| {
            div()
                .flex()
                .justify_between()
                .text_sm()
                .child(div().text_color(theme.muted_foreground).child(label))
                .child(value)
        };
        let action: SharedString = if staking { "Stake".into() } else { "Unstake".into() };
        let stake_card = div()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .rounded(theme.radius * 1.5)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .child(Tabs::new("stake-tab", self.tab).tab("Stake").tab("Unstake").on_select(cx.listener(
                |this, ix: &usize, window, cx| {
                    this.tab = *ix;
                    this.tab_cell.set(*ix);
                    if let Some(form) = this.amount_form.clone() {
                        form.update(cx, |form, cx| form.reset(window, cx));
                    }
                    cx.notify();
                },
            )))
            .child(
                f.field("amount").label(if staking { "Amount to stake" } else { "Amount to unstake" }).child(
                    InputGroup::new(input)
                        .trailing(Button::new("max", "Max").style(ButtonStyle::NewYork).variant(ButtonVariant::Secondary).size(ButtonSize::Xs).on_click(max))
                        .trailing(div().text_sm().text_color(theme.muted_foreground).child("ETH")),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(row(if staking { "Available" } else { "Staked" }, format!("{} ETH", format_amount(limit, DECIMALS, 4))))
                    .child(row(
                        if staking { "You receive" } else { "stSMPL burned" },
                        format!("{} stSMPL", shares.map_or("0".into(), |s| format_amount(s, DECIMALS, 6))),
                    ))
                    .child(row("Exchange rate", format!("1 stSMPL = {} ETH", format_amount(rate, DECIMALS, 6))))
                    .child(row(
                        if staking { "Est. yearly rewards" } else { "Unlock time" },
                        if staking {
                            units.map_or("0 ETH".into(), |u| {
                                u.checked_mul(APY_BPS).map_or("Unavailable".into(), |y| format!("{} ETH", format_amount(y / BPS, DECIMALS, 4)))
                            })
                        } else {
                            "~3 days".into()
                        },
                    )),
            )
            .when(!staking, |this| {
                this.child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .p_3()
                        .rounded(theme.radius)
                        .bg(theme.muted)
                        .text_xs()
                        .child(icon(LOCK).flex_none().size(px(14.0)).text_color(theme.foreground))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child("Unstaked ETH is locked for about 3 days before you can withdraw it."),
                        ),
                )
            })
            .child(
                div().flex().flex_col().child(
                    Button::new("stake", action.clone()).style(ButtonStyle::NewYork).size(ButtonSize::Lg).on_click(form.handle_submit_with(
                        move |values, _, cx| {
                            if let Ok(units) = parse_units(&values.amount, DECIMALS) {
                                // The host sends the transaction with `units`, never the display string.
                                toast(
                                    Toast::new(format!("{action} submitted"))
                                        .kind(ToastKind::Success)
                                        .description(format!("{} ETH", format_units(units, DECIMALS))),
                                    cx,
                                );
                            }
                        },
                        |_, _, _| {},
                    )),
                ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(icon(INFO).size(px(12.0)).text_color(theme.muted_foreground))
                    .child("Sample pool. Rewards are not guaranteed."),
            );

        div()
            .size_full()
            .flex()
            .justify_center()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .w_full()
                    .max_w(px(1100.0))
                    .flex()
                    .gap_8()
                    .p_8()
                    .child(div().flex_1().min_w_0().flex().flex_col().gap_6().child(hero).child(chart).child(claim))
                    .child(
                        div()
                            .w(px(380.0))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child("Your position"))
                                    .child(Badge::new(format!("{} APY", format_bps(APY_BPS))).variant(BadgeVariant::Secondary)),
                            )
                            .child(stake_card),
                    ),
            )
            .child(Toaster::new())
    }
}

fn stat(label: &'static str, value: String, sub: String, theme: &Theme) -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_0p5()
        .p_4()
        .rounded(theme.radius * 1.5)
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .child(div().text_xs().text_color(theme.muted_foreground).child(label))
        .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).truncate().child(value))
        .child(div().text_xs().text_color(theme.muted_foreground).child(sub))
}
