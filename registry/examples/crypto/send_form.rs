//! Send Form
//!
//! Sending ETH on Base: a recipient field that takes a pasted address or a name and resolves it
//! to an address chip, an amount field whose Max leaves room for the network fee, and a choice of
//! three fee speeds. Review stays disabled and says what is missing until all three are valid.
//! @order 21
//! @height 760

use gpui::{Context, Entity, FontWeight, SharedString, Subscription, Window, div, prelude::*, px};

use crate::icons::{INFO, X, icon};
use crate::theme::ActiveTheme;
use crate::ui::address::{Address, AddressTruncation};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::chain_icon::ChainIcon;
use crate::ui::chains::Chain;
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::onchain::{Address as EvmAddress, AddressError, format_amount, format_units, mul_div};
use crate::ui::toast::{Toast, Toaster, toast};
use crate::ui::token_amount::{TokenAmountEvent, TokenAmountInput};

const ETH_DECIMALS: u8 = 18;
/// Sample balance: 1.4821 ETH.
const BALANCE_WEI: u128 = 1_482_100_000_000_000_000;
/// Sample ETH price: $2,000, in USD with 8 decimals.
const ETH_PRICE_E8: u128 = 200_000_000_000;
/// A plain ETH transfer always uses 21,000 gas.
const TRANSFER_GAS: u128 = 21_000;
/// Gwei has 9 decimals.
const GWEI_DECIMALS: u8 = 9;

struct Speed {
    name: &'static str,
    wait: &'static str,
    /// Max fee per gas in wei. Base fees are a fraction of a gwei.
    wei_per_gas: u128,
}

/// Sample fee levels for a quiet Base block.
const SPEEDS: [Speed; 3] = [
    Speed {
        name: "Slow",
        wait: "~1 min",
        wei_per_gas: 20_000_000,
    },
    Speed {
        name: "Normal",
        wait: "~10 s",
        wei_per_gas: 100_000_000,
    },
    Speed {
        name: "Fast",
        wait: "~4 s",
        wei_per_gas: 250_000_000,
    },
];

/// Fake names and addresses: patterned so they belong to no one. A real app resolves names with
/// ENS (or the chain's name service) and checks the reverse record.
const NAMES: [(&str, &str); 2] = [
    ("alice.eth", "0x00000000000000000000000000000000000A11cE"),
    ("bob.eth", "0x0000000000000000000000000000000000000B0b"),
];
/// Addresses this wallet has sent to before. Also fake.
const HISTORY: [&str; 1] = ["0x0000000000000000000000000000000000000B0b"];
/// A fake address with no name, and the same address with one letter's case flipped, which
/// breaks its EIP-55 checksum the way a typo would.
const NEW_ADDRESS: &str = "0x00000000000000000000000000000000000Fee01";
const BAD_CHECKSUM: &str = "0x00000000000000000000000000000000000fEe01";

/// What the recipient field holds.
#[derive(Clone, PartialEq)]
enum Recipient {
    Empty,
    /// Still being typed: part of an address or a name.
    Incomplete,
    Resolved {
        address: String,
        name: Option<&'static str>,
    },
    Invalid(SharedString),
}

fn resolve(text: &str) -> Recipient {
    let text = text.trim();
    if text.is_empty() {
        return Recipient::Empty;
    }
    if text.starts_with("0x") || text.starts_with("0X") {
        return match EvmAddress::parse(text) {
            // Shorter than 42 characters reads as still typing; longer is a mistake.
            Err(AddressError::WrongLength) if text.len() < 42 => Recipient::Incomplete,
            Err(error) => Recipient::Invalid(error.to_string().into()),
            Ok(address) => Recipient::Resolved {
                address: address.checksummed(),
                name: None,
            },
        };
    }
    let lower = text.to_ascii_lowercase();
    if lower.ends_with(".eth") {
        return match NAMES.iter().find(|(name, _)| *name == lower) {
            Some((name, address)) => Recipient::Resolved {
                address: address.to_string(),
                name: Some(name),
            },
            None => Recipient::Invalid(format!("No address found for {lower}.").into()),
        };
    }
    if lower.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
        Recipient::Incomplete
    } else {
        Recipient::Invalid("Enter an 0x address or a name like alice.eth.".into())
    }
}

fn fee_wei(speed: usize) -> u128 {
    TRANSFER_GAS * SPEEDS[speed].wei_per_gas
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

pub struct SendFormPattern {
    recipient_input: Option<Entity<TextInput>>,
    amount_input: Option<Entity<TokenAmountInput>>,
    recipient: Recipient,
    amount: Option<u128>,
    speed: usize,
    _subscriptions: Vec<Subscription>,
}

impl Default for SendFormPattern {
    fn default() -> Self {
        Self {
            recipient_input: None,
            amount_input: None,
            recipient: Recipient::Empty,
            amount: None,
            speed: 1,
            _subscriptions: Vec::new(),
        }
    }
}

impl SendFormPattern {
    /// What Max may fill: the balance less the fee at the chosen speed, so the send can pay it.
    fn spendable(&self) -> u128 {
        BALANCE_WEI.saturating_sub(fee_wei(self.speed))
    }

    /// The inputs need a window, so they are made on first render.
    fn ensure_inputs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<TextInput>, Entity<TokenAmountInput>) {
        if let (Some(recipient), Some(amount)) = (&self.recipient_input, &self.amount_input) {
            return (recipient.clone(), amount.clone());
        }
        let recipient = cx.new(|cx| TextInput::new(cx).placeholder("0x… or name.eth").bare());
        let spendable = self.spendable();
        let amount = cx.new(|cx| {
            TokenAmountInput::new("ETH", ETH_DECIMALS, window, cx)
                .chain(Chain::Base)
                .balance(spendable)
                .price(2_000.0)
        });
        self._subscriptions.push(cx.subscribe(&recipient, |this, input, _, cx| {
            this.recipient = resolve(&input.read(cx).text());
            let invalid = matches!(this.recipient, Recipient::Invalid(_));
            input.update(cx, |input, cx| input.set_invalid(invalid, cx));
            cx.notify();
        }));
        self._subscriptions
            .push(cx.subscribe(&amount, |this, _, event: &TokenAmountEvent, cx| {
                let TokenAmountEvent::Change(amount) = event;
                this.amount = *amount;
                cx.notify();
            }));
        self.recipient_input = Some(recipient.clone());
        self.amount_input = Some(amount.clone());
        (recipient, amount)
    }

    fn set_speed(&mut self, speed: usize, cx: &mut Context<Self>) {
        self.speed = speed;
        let spendable = self.spendable();
        if let Some(amount) = &self.amount_input {
            amount.update(cx, |amount, cx| amount.set_balance(Some(spendable), cx));
        }
        cx.notify();
    }

    /// What stops the send, in the order the form reads; `None` when it can go to review.
    fn problem(&self) -> Option<&'static str> {
        if fee_wei(self.speed) > BALANCE_WEI {
            return Some("Not enough ETH for the network fee");
        }
        match self.recipient {
            Recipient::Empty | Recipient::Incomplete => return Some("Enter a recipient"),
            Recipient::Invalid(_) => return Some("Check the recipient"),
            Recipient::Resolved { .. } => {}
        }
        match self.amount {
            None | Some(0) => Some("Enter an amount"),
            Some(amount) if amount > self.spendable() => Some("Not enough ETH"),
            Some(_) => None,
        }
    }
}

impl Render for SendFormPattern {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (recipient_input, amount_input) = self.ensure_inputs(window, cx);
        let theme = cx.theme().clone();

        let clear = (!matches!(self.recipient, Recipient::Empty)).then(|| {
            let input = recipient_input.clone();
            Button::new("clear-recipient", "")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .icon_only()
                .leading(icon(X).size(px(14.0)).text_color(theme.muted_foreground))
                .on_click(move |_, window, cx| input.update(cx, |input, cx| input.set_text("", window, cx)))
        });
        let mut recipient_field = Field::new()
            .label("To")
            .child(InputGroup::new(recipient_input.clone()).when_some(clear, |group, clear| group.trailing(clear)));
        if let Recipient::Invalid(error) = &self.recipient {
            recipient_field = recipient_field.error(error.clone());
        }

        let resolved = match &self.recipient {
            Recipient::Resolved { address, name } => {
                let first_time = !HISTORY.contains(&address.as_str());
                let chip = Address::new("recipient", address.clone())
                    .truncation(AddressTruncation::Medium)
                    .when_some(*name, |chip, name| chip.name(name));
                Some(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_3()
                        .rounded(theme.radius)
                        .bg(theme.muted)
                        .child(chip)
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .gap_1p5()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(icon(INFO).size(px(14.0)).mt(px(1.0)).text_color(theme.muted_foreground))
                                .child(div().flex_1().min_w_0().child(if first_time {
                                    "First time sending to this address. Check the first and last characters."
                                } else {
                                    "You have sent to this address before."
                                })),
                        ),
                )
            }
            _ => None,
        };

        // The demo has no clipboard to paste from, so these fill the field the way a paste would.
        let sample = |id: &'static str, label: &'static str, text: &'static str| {
            let input = recipient_input.clone();
            Button::new(id, label)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .on_click(move |_, window, cx| input.update(cx, |input, cx| input.set_text(text, window, cx)))
        };
        let samples = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1p5()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child("Try")
            .child(sample("try-alice", "alice.eth", "alice.eth"))
            .child(sample("try-bob", "bob.eth", "bob.eth"))
            .child(sample("try-new", "New address", NEW_ADDRESS))
            .child(sample("try-typo", "Mistyped address", BAD_CHECKSUM))
            .child(sample("try-unknown", "carol.eth", "carol.eth"));

        // Three equal segments that span the card, so their edges line up with the inputs above.
        // ToggleGroup sizes its items to their content, which can't fill a fixed width exactly.
        let speeds = div()
            .w_full()
            .flex()
            .gap_2()
            .children(SPEEDS.iter().enumerate().map(|(ix, speed)| {
                let selected = ix == self.speed;
                let wei = TRANSFER_GAS * speed.wei_per_gas;
                div()
                    .id(("fee-speed", ix))
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_0p5()
                    .py_2()
                    .rounded(theme.radius)
                    .border_1()
                    .border_color(theme.input)
                    .bg(if selected { theme.accent } else { theme.background })
                    .text_color(if selected {
                        theme.accent_foreground
                    } else {
                        theme.foreground
                    })
                    .cursor_pointer()
                    .hover(|style| style.bg(theme.accent))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_speed(ix, cx)))
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(speed.name))
                    .child(div().text_xs().child(format!("{} · {}", speed.wait, fee_usd(wei))))
            }));
        let fee = fee_wei(self.speed);
        let fee_line = div()
            .flex()
            .justify_between()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(format!(
                "{} gas × {} gwei",
                format_amount(TRANSFER_GAS, 0, 0),
                format_amount(SPEEDS[self.speed].wei_per_gas, GWEI_DECIMALS, 2)
            ))
            .child(format!(
                "{} ETH · {}",
                format_amount(fee, ETH_DECIMALS, 8),
                fee_usd(fee)
            ));

        let problem = self.problem();
        let summary = match (&self.recipient, self.amount) {
            (Recipient::Resolved { address, name }, Some(amount)) => Some(format!(
                "{} ETH to {} on Base, fee {}",
                format_units(amount, ETH_DECIMALS),
                name.map(SharedString::from)
                    .unwrap_or_else(|| EvmAddress::parse(address).map_or(address.clone(), |a| a.short()).into()),
                fee_usd(fee)
            )),
            _ => None,
        };
        let review = Button::new("review", problem.unwrap_or("Review"))
            .size(ButtonSize::Lg)
            .disabled(problem.is_some())
            .on_click(move |_, _, cx| {
                // The next pattern, Review Transaction, picks up from here.
                if let Some(summary) = &summary {
                    toast(Toast::new("Ready to review").description(summary.clone()), cx);
                }
            });

        div()
            .w(px(440.0))
            .flex()
            .flex_col()
            .gap_5()
            .p_5()
            .rounded(theme.radius * 2.0)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child("Send ETH"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child(ChainIcon::new(Chain::Base).size(px(16.0)))
                            .child("Base"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(recipient_field)
                    .children(resolved)
                    .child(samples),
            )
            .child(
                Field::new()
                    .label("Amount")
                    .description(format!(
                        "Max keeps {} ETH for the network fee.",
                        format_amount(fee, ETH_DECIMALS, 8)
                    ))
                    .child(amount_input),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Network fee"))
                    .child(speeds)
                    .child(fee_line),
            )
            .child(div().w_full().flex().flex_col().child(review))
            .child(Toaster::new())
    }
}
