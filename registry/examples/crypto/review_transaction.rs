//! Review Transaction
//!
//! The last step before broadcast. It leads with what the simulation says will change in your
//! balances, keeps the fee, network and nonce in a details section, and puts warnings right above
//! the button. Risky sends confirm with press and hold; the rest with a click. The scenario
//! switch plays a new recipient, an unlimited approval and a reverted simulation.
//! @order 23
//! @height 720

use std::time::Duration;

use gpui::{AnyElement, Context, FontWeight, MouseButton, SharedString, Task, Window, div, prelude::*, px, relative};

use crate::icons::{CHEVRON_DOWN, CHEVRON_RIGHT, REFRESH_CCW, icon};
use crate::theme::ActiveTheme;
use crate::ui::address::Address;
use crate::ui::alert::{Alert, AlertIcon, AlertVariant};
use crate::ui::asset_icon::AssetIcon;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::chain_icon::ChainIcon;
use crate::ui::chains::Chain;
use crate::ui::collapsible::Collapsible;
use crate::ui::onchain::{format_amount, format_usd_cents, mul_div, usd_cents};
use crate::ui::skeleton::Skeleton;
use crate::ui::spinner::{Spinner, SpinnerSize};
use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};
use crate::ui::tx_hash::{TxHash, TxStatus, TxStatusBadge};

/// How long each sample step takes. A real app waits on its simulation API, the wallet, and the
/// RPC node.
const SIMULATE: Duration = Duration::from_millis(1_000);
const SIGN: Duration = Duration::from_millis(1_200);
const BROADCAST: Duration = Duration::from_millis(1_400);
const CONFIRM: Duration = Duration::from_millis(2_000);
/// Press and hold for 1.2 s. The fill steps every 20 ms, but only the single `HOLD` timer
/// confirms, so slow ticks can't stretch the hold.
const HOLD: Duration = Duration::from_millis(1_200);
const HOLD_TICK: Duration = Duration::from_millis(20);
const HOLD_TICKS: u32 = 60;

/// Sample prices, USD with 8 decimals.
const ETH_PRICE_E8: u128 = 200_000_000_000;
const USDC_PRICE_E8: u128 = 100_000_000;
/// The sample transactions' fee per gas: 0.1 gwei, typical for Base.
const WEI_PER_GAS: u128 = 100_000_000;
const NONCE: u128 = 142;

/// Fake addresses and hash: patterned so they belong to no one.
const ALICE: &str = "0x00000000000000000000000000000000000A11cE";
const BOB: &str = "0x0000000000000000000000000000000000000B0b";
const ROUTER: &str = "0x000000000000000000000000000000000000c0DE";
const TX_HASH: &str = "0x00000000000000000000000000000000000000000000000000000000000a11ce";

#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    KnownRecipient,
    NewRecipient,
    UnlimitedApproval,
    Reverts,
}

const SCENARIOS: [(Scenario, &str); 4] = [
    (Scenario::KnownRecipient, "Known recipient"),
    (Scenario::NewRecipient, "New recipient"),
    (Scenario::UnlimitedApproval, "Approval"),
    (Scenario::Reverts, "Reverts"),
];

impl Scenario {
    /// Risky sends need a deliberate press and hold, so a stray click can't confirm them.
    fn risky(self) -> bool {
        matches!(self, Scenario::NewRecipient | Scenario::UnlimitedApproval)
    }

    fn gas(self) -> u128 {
        match self {
            Scenario::KnownRecipient | Scenario::NewRecipient => 21_000,
            Scenario::UnlimitedApproval => 46_000,
            Scenario::Reverts => 65_000,
        }
    }

    fn action(self) -> &'static str {
        match self {
            Scenario::UnlimitedApproval => "Approve",
            _ => "Send",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Simulating,
    Ready,
    /// Waiting for the wallet to sign.
    Signing,
    Broadcasting,
    Sent(TxStatus),
    /// The simulation failed, so sending would only burn the fee.
    Reverted,
}

/// One line of the simulated balance changes.
struct Change {
    symbol: &'static str,
    who: SharedString,
    amount: SharedString,
    value: SharedString,
    incoming: bool,
}

pub struct ReviewTransactionPattern {
    scenario: Scenario,
    phase: Phase,
    details_open: bool,
    hold_ticks: u32,
    /// The hold's confirm timer and its fill animation; dropping them cancels the hold.
    hold: Option<(Task<()>, Task<()>)>,
    /// The running simulation or send. Replacing or dropping it cancels it, so a reset never
    /// gets a late update from the flow it replaced.
    flow: Option<Task<()>>,
}

impl Default for ReviewTransactionPattern {
    fn default() -> Self {
        Self {
            scenario: Scenario::NewRecipient,
            phase: Phase::Simulating,
            details_open: false,
            hold_ticks: 0,
            hold: None,
            flow: None,
        }
    }
}

/// A fee's dollar value to a tenth of a cent, since Base fees are well under one: `$0.004`.
fn fee_usd(wei: u128) -> String {
    // wei × price_e8 / 10^(18 + 8) dollars, times 1,000 for mills: divide by 10^23.
    let mills = mul_div(wei, ETH_PRICE_E8, 100_000_000_000_000_000_000_000).unwrap_or(0);
    match mills {
        0 if wei > 0 => "< $0.001".to_string(),
        0..=9 => format!("$0.00{mills}"),
        _ => format!("${}.{:02}", mills / 1000, mills % 1000 / 10),
    }
}

fn eth_change(who: &str, wei: u128, incoming: bool) -> Change {
    let sign = if incoming { "+" } else { "\u{2212}" };
    Change {
        symbol: "ETH",
        who: who.to_string().into(),
        amount: format!("{sign}{} ETH", format_amount(wei, 18, 6)).into(),
        value: usd_cents(wei, 18, ETH_PRICE_E8)
            .map_or(String::new(), format_usd_cents)
            .into(),
        incoming,
    }
}

fn usdc_change(who: &str, units: u128, incoming: bool) -> Change {
    let sign = if incoming { "+" } else { "\u{2212}" };
    Change {
        symbol: "USDC",
        who: who.to_string().into(),
        amount: format!("{sign}{} USDC", format_amount(units, 6, 2)).into(),
        value: usd_cents(units, 6, USDC_PRICE_E8)
            .map_or(String::new(), format_usd_cents)
            .into(),
        incoming,
    }
}

/// 0.25 ETH.
const SEND_WEI: u128 = 250_000_000_000_000_000;

fn changes(scenario: Scenario) -> Vec<Change> {
    match scenario {
        Scenario::KnownRecipient => vec![
            eth_change("You send", SEND_WEI, false),
            eth_change("bob.eth receives", SEND_WEI, true),
        ],
        Scenario::NewRecipient => vec![
            eth_change("You send", SEND_WEI, false),
            eth_change("alice.eth receives", SEND_WEI, true),
        ],
        Scenario::UnlimitedApproval => vec![Change {
            symbol: "USDC",
            who: "Sample Router can spend".into(),
            amount: "Unlimited USDC".into(),
            value: "No change until it spends".into(),
            incoming: false,
        }],
        Scenario::Reverts => vec![
            usdc_change("You send", 1_000_000_000, false),
            usdc_change("Sample Vault receives", 1_000_000_000, true),
        ],
    }
}

impl ReviewTransactionPattern {
    fn simulate(&mut self, cx: &mut Context<Self>) {
        self.phase = Phase::Simulating;
        let reverts = self.scenario == Scenario::Reverts;
        self.flow = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SIMULATE).await;
            this.update(cx, |this, cx| {
                this.phase = if reverts { Phase::Reverted } else { Phase::Ready };
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.hold = None;
        self.hold_ticks = 0;
        self.simulate(cx);
    }

    fn set_scenario(&mut self, scenario: Scenario, cx: &mut Context<Self>) {
        self.scenario = scenario;
        self.reset(cx);
    }

    /// Plays the wallet signing, the broadcast, and the first confirmation.
    fn confirm(&mut self, cx: &mut Context<Self>) {
        if self.phase != Phase::Ready {
            return;
        }
        self.phase = Phase::Signing;
        self.flow = Some(cx.spawn(async move |this, cx| {
            let steps = [
                (SIGN, Phase::Broadcasting),
                (BROADCAST, Phase::Sent(TxStatus::Pending)),
                (CONFIRM, Phase::Sent(TxStatus::Success)),
            ];
            for (wait, next) in steps {
                cx.background_executor().timer(wait).await;
                let updated = this.update(cx, |this, cx| {
                    this.phase = next;
                    cx.notify();
                });
                if updated.is_err() {
                    return;
                }
            }
        }));
        cx.notify();
    }

    fn start_hold(&mut self, cx: &mut Context<Self>) {
        if self.phase != Phase::Ready {
            return;
        }
        self.hold_ticks = 0;
        let done = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HOLD).await;
            this.update(cx, |this, cx| {
                this.hold_ticks = HOLD_TICKS;
                this.confirm(cx);
            })
            .ok();
        });
        let fill = cx.spawn(async move |this, cx| {
            for tick in 1..HOLD_TICKS {
                cx.background_executor().timer(HOLD_TICK).await;
                let updated = this.update(cx, |this, cx| {
                    this.hold_ticks = this.hold_ticks.max(tick);
                    cx.notify();
                });
                if updated.is_err() {
                    return;
                }
            }
        });
        self.hold = Some((done, fill));
        cx.notify();
    }

    /// Letting go early cancels; the fill drops back to empty.
    fn release(&mut self, cx: &mut Context<Self>) {
        if self.hold.take().is_some() {
            self.hold_ticks = 0;
            cx.notify();
        }
    }
}

impl Render for ReviewTransactionPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The first render starts the first simulation; Default can't spawn tasks.
        if self.flow.is_none() {
            self.simulate(cx);
        }
        let theme = cx.theme().clone();
        let muted = theme.muted_foreground;
        let scenario = self.scenario;
        let simulating = self.phase == Phase::Simulating;

        let scenarios = SCENARIOS.iter().fold(
            ToggleGroup::new("scenario", ToggleGroupMode::Single)
                .variant(ToggleVariant::Outline)
                .size(ToggleSize::Sm)
                .selected(SCENARIOS.iter().position(|(s, _)| *s == scenario))
                .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                    if let Some(&ix) = selected.first() {
                        this.set_scenario(SCENARIOS[ix].0, cx);
                    }
                })),
            |group, (_, label)| group.item(*label),
        );

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child("Review"))
                    .child(div().text_xs().text_color(muted).child(if simulating {
                        "Simulating on Base…"
                    } else {
                        "Simulated on Base just now"
                    })),
            )
            .child(
                Button::new("reset", "Reset")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .leading(icon(REFRESH_CCW).size(px(14.0)).text_color(theme.foreground))
                    .on_click(cx.listener(|this, _, _, cx| this.reset(cx))),
            );

        let balance_rows: AnyElement = if simulating {
            (0..2usize)
                .fold(div().flex().flex_col().gap_3(), |list, ix| {
                    list.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .h(px(40.0))
                            .child(Skeleton::new(("sim-icon", ix)).size(px(32.0)).rounded_full())
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(Skeleton::new(("sim-who", ix)).h(px(14.0)).w(px(120.0)))
                                    .child(Skeleton::new(("sim-amount", ix)).h(px(12.0)).w(px(72.0))),
                            )
                            .child(Skeleton::new(("sim-value", ix)).h(px(14.0)).w(px(64.0))),
                    )
                })
                .into_any_element()
        } else {
            changes(scenario)
                .into_iter()
                .fold(div().flex().flex_col().gap_3(), |list, change| {
                    list.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .h(px(40.0))
                            .child(
                                AssetIcon::new(change.symbol)
                                    .chain(Chain::Base)
                                    .size(px(32.0))
                                    .ring_color(theme.card),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(div().text_sm().text_color(muted).child(change.who))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.foreground)
                                            .child(change.amount),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_sm()
                                    .text_color(if change.incoming { muted } else { theme.foreground })
                                    .child(change.value),
                            ),
                    )
                })
                .into_any_element()
        };

        let fee = scenario.gas() * WEI_PER_GAS;
        let detail = |label: &'static str, value: AnyElement| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .min_h(px(28.0))
                .text_sm()
                .child(div().text_color(muted).child(label))
                .child(value)
        };
        let (to_label, to) = match scenario {
            Scenario::KnownRecipient => ("To", Address::new("detail-to", BOB).name("bob.eth")),
            Scenario::NewRecipient => ("To", Address::new("detail-to", ALICE).name("alice.eth")),
            Scenario::UnlimitedApproval => ("Spender", Address::new("detail-to", ROUTER).name("Sample Router")),
            Scenario::Reverts => ("Contract", Address::new("detail-to", ROUTER).name("Sample Vault")),
        };
        let open = self.details_open;
        let details = Collapsible::new("details", open)
            .trigger(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .font_weight(FontWeight::MEDIUM)
                            .child(
                                icon(if open { CHEVRON_DOWN } else { CHEVRON_RIGHT })
                                    .size(px(16.0))
                                    .text_color(muted),
                            )
                            .child("Details"),
                    )
                    .child(div().text_color(muted).child(format!("Fee {}", fee_usd(fee)))),
            )
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.details_open = *open;
                cx.notify();
            }))
            .content(
                div()
                    .flex()
                    .flex_col()
                    .pt_2()
                    .pl_5()
                    .child(detail(
                        "Network fee",
                        div()
                            .child(format!("{} ETH · {}", format_amount(fee, 18, 8), fee_usd(fee)))
                            .into_any_element(),
                    ))
                    .child(detail(
                        "Network",
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(ChainIcon::new(Chain::Base).size(px(16.0)))
                            .child("Base")
                            .into_any_element(),
                    ))
                    .child(detail(to_label, to.into_any_element()))
                    .child(detail(
                        "Nonce",
                        div().child(format_amount(NONCE, 0, 0)).into_any_element(),
                    )),
            );

        let warning: Option<AnyElement> = match (self.phase, scenario) {
            (Phase::Simulating | Phase::Sent(_), _) => None,
            (Phase::Reverted, _) => Some(
                Alert::new("This transaction would fail")
                    .description(
                        "Simulation reverted: transfer amount exceeds balance. Sending it anyway would still cost the network fee.",
                    )
                    .icon(AlertIcon::CircleAlert)
                    .variant(AlertVariant::Destructive)
                    .into_any_element(),
            ),
            (_, Scenario::NewRecipient) => Some(
                Alert::new("New recipient")
                    .description("You haven't sent to this address before. Check the first and last characters.")
                    .icon(AlertIcon::TriangleAlert)
                    .into_any_element(),
            ),
            (_, Scenario::UnlimitedApproval) => Some(
                Alert::new("Unlimited approval")
                    .description(
                        "Sample Router can move all of your USDC, now and later, until you revoke it. Approve only the amount you need.",
                    )
                    .icon(AlertIcon::TriangleAlert)
                    .variant(AlertVariant::Destructive)
                    .into_any_element(),
            ),
            _ => None,
        };

        let action = scenario.action();
        let busy = |id: &'static str, label: &'static str| {
            Button::new(id, label)
                .size(ButtonSize::Lg)
                .disabled(true)
                .leading(Spinner::new().size(SpinnerSize::Sm).color(theme.primary_foreground))
                .into_any_element()
        };
        let footer: AnyElement = match self.phase {
            Phase::Simulating => Button::new("confirm", action)
                .size(ButtonSize::Lg)
                .disabled(true)
                .into_any_element(),
            Phase::Reverted => Button::new("confirm", "Can't send: simulation failed")
                .size(ButtonSize::Lg)
                .disabled(true)
                .into_any_element(),
            Phase::Ready if scenario.risky() => {
                let progress = self.hold_ticks as f32 / HOLD_TICKS as f32;
                let label = if self.hold.is_some() {
                    "Keep holding…".to_string()
                } else {
                    format!("Hold to {}", action.to_lowercase())
                };
                let (bg, fg) = if scenario == Scenario::UnlimitedApproval {
                    (theme.destructive, theme.destructive_foreground)
                } else {
                    (theme.primary, theme.primary_foreground)
                };
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .id("hold-to-confirm")
                            .relative()
                            .h(px(40.0))
                            .w_full()
                            .rounded(theme.radius)
                            .bg(bg)
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.start_hold(cx)))
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.release(cx)))
                            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _, _, cx| this.release(cx)))
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .bottom_0()
                                    .w(relative(progress))
                                    .rounded(theme.radius)
                                    .bg(fg.opacity(0.25)),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .size_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(fg)
                                    .child(label),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_center()
                            .text_color(muted)
                            .child("Press and hold for about a second. Letting go cancels."),
                    )
                    .into_any_element()
            }
            Phase::Ready => Button::new("confirm", action)
                .size(ButtonSize::Lg)
                .on_click(cx.listener(|this, _, _, cx| this.confirm(cx)))
                .into_any_element(),
            Phase::Signing => busy("signing", "Confirm in your wallet"),
            Phase::Broadcasting => busy("broadcasting", "Broadcasting"),
            Phase::Sent(status) => div()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(match status {
                            TxStatus::Success => "Confirmed on Base",
                            _ => "Sent. Waiting for a block",
                        }))
                        .child(TxStatusBadge::new(status)),
                )
                .child(TxHash::new("sent-tx", TX_HASH).chain(Chain::Base))
                .into_any_element(),
        };

        div()
            .w(px(440.0))
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1p5()
                    .child(div().text_xs().text_color(muted).child("Scenario"))
                    .child(scenarios),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_5()
                    .rounded(theme.radius * 2.0)
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.card)
                    .child(header)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(muted)
                                    .child("Balance changes"),
                            )
                            .child(balance_rows),
                    )
                    .child(div().pt_3().border_t_1().border_color(theme.border).child(details))
                    .children(warning)
                    .child(footer),
            )
    }
}
