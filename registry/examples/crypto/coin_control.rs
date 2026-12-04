//! Coin Control
//!
//! A Bitcoin send that shows which coins it spends. Bitcoin has no balance to subtract from: a
//! send spends whole coins (UTXOs), pays the recipient, and returns the rest as change to a fresh
//! address. Pick coins automatically or by hand, choose a fee rate in sat/vB, and review the
//! unsigned transaction's inputs and outputs before signing.
//! @order 22
//! @height 780

use gpui::{AnyElement, Context, Entity, FontWeight, Hsla, SharedString, Subscription, Window, div, prelude::*, px};

use crate::icons::{ARROW_DOWN, ARROW_LEFT, CHEVRON_DOWN, CHEVRON_RIGHT, icon};
use crate::theme::ActiveTheme;
use crate::ui::address::Address;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::chains::truncate;
use crate::ui::checkbox::Checkbox;
use crate::ui::collapsible::Collapsible;
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::onchain::{format_amount, parse_units};
use crate::ui::table::{Table, TableColumn};
use crate::ui::toast::{Toast, Toaster, toast};
use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

const MONO: &str = "Geist Mono";
const BTC_DECIMALS: u8 = 8;

/// The BIP-173 test vector address (a SegWit v0 key hash from the spec's examples), used so the
/// demo pays no one real.
const RECIPIENT: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
/// 0.015 BTC.
const AMOUNT_SATS: u128 = 1_500_000;
/// Outputs below this many sats cost more to spend than they hold, and nodes won't relay them.
const DUST_SATS: u128 = 546;
/// A custom rate above this is almost certainly a typo.
const MAX_RATE: u128 = 1_000;

struct Coin {
    label: &'static str,
    sats: u128,
    confirmations: u128,
    address: &'static str,
}

/// Sample coins. The addresses are well-formed bech32 for the witness programs 0x00…01 to
/// 0x00…05: patterned, so they belong to no one.
const COINS: [Coin; 5] = [
    Coin {
        label: "Savings",
        sats: 1_200_000,
        confirmations: 1_204,
        address: "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqpc02p7z",
    },
    Coin {
        label: "Exchange withdrawal",
        sats: 450_000,
        confirmations: 312,
        address: "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqzkulhsa",
    },
    Coin {
        label: "Change, March",
        sats: 82_000,
        confirmations: 48,
        address: "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqrt2tzd0",
    },
    Coin {
        label: "Invoice 1042",
        sats: 220_500,
        confirmations: 6,
        address: "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqy2nujv2",
    },
    Coin {
        label: "Tip jar",
        sats: 4_200,
        confirmations: 1,
        address: "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq9h9g83c",
    },
];
/// The wallet's next unused address, where change goes. Fake, as above (program 0x00…0c).
const CHANGE_ADDRESS: &str = "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqv58c7jh";

/// Fee rate presets in sat/vB, with the wait each usually gets.
const PRESETS: [(&str, u128); 3] = [("~1 h", 3), ("~30 min", 8), ("Next block", 14)];
const CUSTOM: usize = PRESETS.len();

/// Estimated virtual size in tenths of a vbyte for a P2WPKH spend: about 10.5 vB of overhead,
/// 68 vB per input and 31 vB per output. Tenths keep the half vbyte exact in integers.
fn vsize_tenths(inputs: u128, outputs: u128) -> u128 {
    105 + 680 * inputs + 310 * outputs
}

/// Rate × size, rounded up to a whole sat so the rate is never under the one chosen.
fn fee_sats(rate: u128, inputs: u128, outputs: u128) -> u128 {
    (rate * vsize_tenths(inputs, outputs)).div_ceil(10)
}

fn btc(sats: u128) -> String {
    format!("{} BTC", format_amount(sats, BTC_DECIMALS, BTC_DECIMALS))
}

fn sats(sats: u128) -> String {
    format!("{} sats", format_amount(sats, 0, 0))
}

/// What a set of coins pays at a fee rate.
struct Plan {
    inputs: Vec<usize>,
    fee: u128,
    /// Change sent back to the wallet; `None` when there is none to send.
    change: Option<u128>,
    /// Leftover too small to be its own output, added to the fee instead.
    dust: u128,
    /// Sats still needed to cover the amount and fee.
    shortfall: Option<u128>,
    outputs: u128,
}

fn plan(inputs: Vec<usize>, rate: u128) -> Plan {
    let n = inputs.len() as u128;
    let total: u128 = inputs.iter().map(|&ix| COINS[ix].sats).sum();
    // With change: two outputs. Only worth it if the change clears the dust limit.
    let fee_with_change = fee_sats(rate, n, 2);
    if let Some(change) = total
        .checked_sub(AMOUNT_SATS + fee_with_change)
        .filter(|&c| c >= DUST_SATS)
    {
        return Plan {
            inputs,
            fee: fee_with_change,
            change: Some(change),
            dust: 0,
            shortfall: None,
            outputs: 2,
        };
    }
    // Without change: one output, and whatever is left over goes to the miner.
    let fee_alone = fee_sats(rate, n, 1);
    match total.checked_sub(AMOUNT_SATS + fee_alone) {
        Some(dust) => Plan {
            inputs,
            fee: fee_alone + dust,
            change: None,
            dust,
            shortfall: None,
            outputs: 1,
        },
        None => Plan {
            inputs,
            fee: fee_alone,
            change: None,
            dust: 0,
            shortfall: Some(AMOUNT_SATS + fee_alone - total),
            outputs: 1,
        },
    }
}

/// Largest coins first until the send is covered: few inputs keep the fee down. Real wallets
/// also weigh privacy and future fees (Branch and Bound, as in Bitcoin Core).
fn auto_select(rate: u128) -> Plan {
    let mut order: Vec<usize> = (0..COINS.len()).collect();
    order.sort_by(|a, b| COINS[*b].sats.cmp(&COINS[*a].sats));
    for count in 1..=order.len() {
        let picked = plan(order[..count].to_vec(), rate);
        if picked.shortfall.is_none() {
            return picked;
        }
    }
    plan(order, rate)
}

/// Rough age from confirmations at one block per ~10 minutes.
fn age(confirmations: u128) -> String {
    let minutes = confirmations * 10;
    match minutes {
        0..=59 => format!("{minutes} min"),
        60..=1_439 => format!("{} h", minutes / 60),
        _ => format!("{} days", minutes / 1_440),
    }
}

pub struct CoinControlPattern {
    manual: bool,
    /// Coins ticked in manual mode.
    checked: [bool; COINS.len()],
    preset: usize,
    custom_input: Option<Entity<TextInput>>,
    custom_text: SharedString,
    auto_open: bool,
    reviewing: bool,
    _subscription: Option<Subscription>,
}

impl Default for CoinControlPattern {
    fn default() -> Self {
        Self {
            manual: false,
            checked: [true, false, true, true, false],
            preset: 1,
            custom_input: None,
            custom_text: SharedString::default(),
            auto_open: false,
            reviewing: false,
            _subscription: None,
        }
    }
}

impl CoinControlPattern {
    fn custom_input(&mut self, cx: &mut Context<Self>) -> Entity<TextInput> {
        if let Some(input) = &self.custom_input {
            return input.clone();
        }
        let input = cx.new(|cx| TextInput::new(cx).placeholder("20").bare());
        self._subscription = Some(cx.subscribe(&input, |this, input, _, cx| {
            this.custom_text = input.read(cx).text();
            let invalid = !this.custom_text.is_empty() && this.custom_rate().is_err();
            input.update(cx, |input, cx| input.set_invalid(invalid, cx));
            cx.notify();
        }));
        self.custom_input = Some(input.clone());
        input
    }

    /// The typed rate, or why it can't be used. Empty is not an error yet, just not a rate.
    fn custom_rate(&self) -> Result<u128, &'static str> {
        match parse_units(&self.custom_text, 0) {
            Ok(0) => Err("The rate must be at least 1 sat/vB."),
            Ok(rate) if rate > MAX_RATE => Err("That rate is far above any recent block."),
            Ok(rate) => Ok(rate),
            Err(_) if self.custom_text.is_empty() => Err(""),
            Err(_) => Err("Enter a whole number of sat/vB."),
        }
    }

    fn rate(&self) -> Option<u128> {
        match self.preset {
            CUSTOM => self.custom_rate().ok(),
            preset => Some(PRESETS[preset].1),
        }
    }

    fn plan(&self, rate: u128) -> Plan {
        if self.manual {
            plan((0..COINS.len()).filter(|&ix| self.checked[ix]).collect(), rate)
        } else {
            auto_select(rate)
        }
    }
}

impl Render for CoinControlPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let custom_input = self.custom_input(cx);
        let theme = cx.theme().clone();
        let rate = self.rate();
        let plan = rate.map(|rate| self.plan(rate));

        let header =
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("Send {} to", btc(AMOUNT_SATS)))
                        .child(Address::new("recipient", RECIPIENT)),
                )
                .child(div().text_xs().text_color(theme.muted_foreground).child(
                    "Bitcoin spends whole coins. What's left over comes back to you as change at a new address.",
                ));

        let body = if self.reviewing {
            match (&plan, rate) {
                (Some(plan), Some(rate)) => review(plan, rate, cx),
                _ => div().into_any_element(),
            }
        } else {
            self.compose(plan.as_ref(), rate, custom_input, cx)
        };

        div()
            .w(px(480.0))
            .flex()
            .flex_col()
            .gap_5()
            .p_5()
            .rounded(theme.radius * 2.0)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .child(header)
            .child(body)
            .child(Toaster::new())
    }
}

impl CoinControlPattern {
    fn compose(
        &self,
        plan: Option<&Plan>,
        rate: Option<u128>,
        custom_input: Entity<TextInput>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let muted = theme.muted_foreground;

        let mode = ToggleGroup::new("coin-mode", ToggleGroupMode::Single)
            .variant(ToggleVariant::Outline)
            .size(ToggleSize::Sm)
            .selected([self.manual as usize])
            .item("Auto")
            .item("Manual")
            .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                // Pressing the active mode would clear it; keep it instead.
                if let Some(&ix) = selected.first() {
                    this.manual = ix == 1;
                    cx.notify();
                }
            }));

        let summary_text = |plan: &Plan| -> String {
            let count = plan.inputs.len();
            let coins = if count == 1 {
                "1 coin selected".to_string()
            } else {
                format!("{count} coins selected")
            };
            match plan.change {
                Some(change) => format!("{coins} · change {}", btc(change)),
                None => format!("{coins} · no change"),
            }
        };
        let status: Option<AnyElement> = plan.and_then(|plan| match plan.shortfall {
            Some(short) => Some(
                div()
                    .text_sm()
                    .text_color(theme.destructive)
                    .child(format!("Select {} more to cover the amount and fee.", sats(short)))
                    .into_any_element(),
            ),
            None if plan.dust > 0 => Some(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(format!(
                        "Change of {} is below the {}-sat dust limit, so it goes to the fee instead.",
                        sats(plan.dust),
                        DUST_SATS
                    ))
                    .into_any_element(),
            ),
            None => None,
        });

        let coins: AnyElement = if self.manual {
            let table = COINS.iter().enumerate().fold(
                Table::new()
                    .id("coins")
                    .column(TableColumn::new("").width(px(32.0)))
                    .column(TableColumn::new("Coin"))
                    .column(TableColumn::new("Age").width(px(84.0)).align_end())
                    .column(TableColumn::new("Amount").width(px(112.0)).align_end()),
                |table, (ix, coin)| {
                    let checked = self.checked[ix];
                    let cells: [AnyElement; 4] = [
                        Checkbox::new(("coin", ix), checked)
                            .on_toggle(cx.listener(move |this, checked: &bool, _, cx| {
                                this.checked[ix] = *checked;
                                cx.notify();
                            }))
                            .into_any_element(),
                        div()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().truncate().child(coin.label))
                            .child(div().text_xs().font_family(MONO).text_color(muted).child(truncate(
                                coin.address,
                                4,
                                4,
                            )))
                            .into_any_element(),
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .child(age(coin.confirmations))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!("{} conf", format_amount(coin.confirmations, 0, 0))),
                            )
                            .into_any_element(),
                        div().child(btc(coin.sats)).into_any_element(),
                    ];
                    if checked {
                        table.selected_row(cells)
                    } else {
                        table.row(cells)
                    }
                },
            );
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(table)
                .children(
                    plan.filter(|p| p.shortfall.is_none())
                        .map(|plan| div().text_sm().text_color(muted).child(summary_text(plan))),
                )
                .children(status)
                .into_any_element()
        } else {
            let open = self.auto_open;
            let picked = plan.map(|plan| {
                plan.inputs
                    .iter()
                    .fold(div().flex().flex_col().gap_1().pt_2().pl_6(), |list, &ix| {
                        let coin = &COINS[ix];
                        list.child(
                            div()
                                .flex()
                                .justify_between()
                                .text_xs()
                                .text_color(muted)
                                .child(format!("{} · {}", coin.label, truncate(coin.address, 4, 4)))
                                .child(btc(coin.sats)),
                        )
                    })
            });
            let mut collapsible = Collapsible::new("auto-coins", open)
                .trigger(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_sm()
                        .child(
                            icon(if open { CHEVRON_DOWN } else { CHEVRON_RIGHT })
                                .size(px(16.0))
                                .text_color(muted),
                        )
                        .child(plan.map(summary_text).unwrap_or_else(|| "Choose a fee rate".into())),
                )
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.auto_open = *open;
                    cx.notify();
                }));
            if let Some(picked) = picked {
                collapsible = collapsible.content(picked);
            }
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded(theme.radius)
                .bg(theme.muted)
                .child(collapsible)
                .children(status)
                .into_any_element()
        };

        let presets = PRESETS
            .iter()
            .map(|(wait, rate)| (SharedString::from(*wait), Some(*rate)))
            .chain([(SharedString::from("Custom"), None)])
            .fold(
                ToggleGroup::new("fee-rate", ToggleGroupMode::Single)
                    .variant(ToggleVariant::Outline)
                    .spacing(px(8.0))
                    .selected([self.preset])
                    .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                        if let Some(&ix) = selected.first() {
                            this.preset = ix;
                            cx.notify();
                        }
                    })),
                |group, (label, rate)| {
                    group.item(
                        div()
                            .w(px(86.0))
                            .py_1p5()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(label)
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::NORMAL)
                                    .child(rate.map_or("sat/vB".to_string(), |rate| format!("{rate} sat/vB"))),
                            ),
                    )
                },
            );
        let custom = (self.preset == CUSTOM).then(|| {
            let mut field = Field::new().child(InputGroup::new(custom_input).trailing(div().text_sm().child("sat/vB")));
            match self.custom_rate() {
                Err(error) if !error.is_empty() => field = field.error(error),
                _ => {}
            }
            field
        });
        let fee_line = match (plan, rate) {
            (Some(plan), Some(rate)) => {
                let n = plan.inputs.len() as u128;
                let tenths = vsize_tenths(n, plan.outputs);
                let vsize = if tenths % 10 == 0 {
                    format!("{}", tenths / 10)
                } else {
                    format!("{}.{}", tenths / 10, tenths % 10)
                };
                let dust = if plan.dust > 0 {
                    format!(" + {} dust", sats(plan.dust))
                } else {
                    String::new()
                };
                format!("Fee {} · {rate} sat/vB × {vsize} vB{dust}", sats(plan.fee))
            }
            _ => "Enter a fee rate".to_string(),
        };

        let problem: Option<&str> = match plan {
            None => Some("Enter a fee rate"),
            Some(plan) if plan.inputs.is_empty() => Some("Select coins"),
            Some(plan) if plan.shortfall.is_some() => Some("Not enough selected"),
            Some(_) => None,
        };

        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Coins"))
                            .child(mode),
                    )
                    .child(coins),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Fee rate"))
                    .child(presets)
                    .children(custom)
                    .child(div().text_xs().text_color(muted).child(fee_line)),
            )
            .child(
                div().w_full().flex().flex_col().child(
                    Button::new("review", problem.unwrap_or("Review"))
                        .size(ButtonSize::Lg)
                        .disabled(problem.is_some())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.reviewing = true;
                            cx.notify();
                        })),
                ),
            )
            .into_any_element()
    }
}

/// The unsigned transaction (PSBT) the wallet would hand to the signer: inputs, outputs and fee.
fn review(plan: &Plan, rate: u128, cx: &mut Context<CoinControlPattern>) -> AnyElement {
    let theme = cx.theme().clone();
    let muted = theme.muted_foreground;
    let section = |title: String| {
        div()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(muted)
            .child(title)
    };
    let line = |left: AnyElement, right: String, color: Hsla| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .min_h(px(28.0))
            .child(div().min_w_0().flex().items_center().gap_2().child(left))
            .child(div().flex_none().text_sm().text_color(color).child(right))
    };

    let inputs = plan.inputs.iter().fold(div().flex().flex_col(), |list, &ix| {
        let coin = &COINS[ix];
        list.child(line(
            div()
                .flex()
                .flex_col()
                .child(div().text_sm().child(coin.label))
                .child(
                    div()
                        .text_xs()
                        .font_family(MONO)
                        .text_color(muted)
                        .child(truncate(coin.address, 4, 4)),
                )
                .into_any_element(),
            btc(coin.sats),
            theme.foreground,
        ))
    });
    let mut outputs = div().flex().flex_col().child(line(
        Address::new("out-recipient", RECIPIENT).into_any_element(),
        btc(AMOUNT_SATS),
        theme.foreground,
    ));
    if let Some(change) = plan.change {
        outputs = outputs.child(line(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(Address::new("out-change", CHANGE_ADDRESS))
                .child(Badge::new("Change").variant(BadgeVariant::Secondary))
                .into_any_element(),
            btc(change),
            theme.foreground,
        ));
    }
    let fee_note = if plan.dust > 0 {
        format!("Includes {} of change too small to keep.", sats(plan.dust))
    } else {
        format!("{rate} sat/vB")
    };

    let (count_in, count_out) = (plan.inputs.len(), plan.outputs);
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Review"))
                .child(Badge::new("Unsigned PSBT").variant(BadgeVariant::Outline)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .child(section(format!("Inputs ({count_in})")))
                .child(inputs)
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .child(icon(ARROW_DOWN).size(px(16.0)).text_color(muted)),
                )
                .child(section(format!("Outputs ({count_out})")))
                .child(outputs)
                .child(
                    div().pt_2().border_t_1().border_color(theme.border).child(line(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_sm().child("Network fee"))
                            .child(div().text_xs().text_color(muted).child(fee_note))
                            .into_any_element(),
                        sats(plan.fee),
                        theme.foreground,
                    )),
                ),
        )
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("back", "Back")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Lg)
                        .leading(icon(ARROW_LEFT).size(px(16.0)).text_color(theme.foreground))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.reviewing = false;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .child(
                            Button::new("sign", "Sign")
                                .size(ButtonSize::Lg)
                                .on_click(move |_, _, cx| {
                                    // The host passes the PSBT to the signer (hardware wallet, keystore),
                                    // then broadcasts the signed transaction.
                                    toast(
                                Toast::new("Sent to signer").description(format!(
                                    "{count_in} inputs, {count_out} outputs. Nothing is broadcast until it is signed."
                                )),
                                cx,
                            );
                                }),
                        ),
                ),
        )
        .into_any_element()
}
