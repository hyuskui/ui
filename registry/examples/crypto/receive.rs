//! Receive
//!
//! The receive screen: a QR code holding a payment URI for the chosen network, so a scanning
//! wallet lands on the right chain, and the full address with its ends in bold, since those are
//! the characters people compare. Request an amount to add it to the code. Bitcoin hands out a
//! fresh address for each request and keeps the earlier ones.
//! @order 20
//! @height 920

use std::time::Duration;

use gpui::{
    Context, Entity, Focusable, FontWeight, HighlightStyle, SharedString, StyledText, Subscription, Task, Window, div,
    prelude::*, px,
};

use crate::icons::{CHECK, CHEVRON_DOWN, CHEVRON_RIGHT, COPY, PLUS, REFRESH_CCW, TRIANGLE_ALERT, X, icon};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::chain_icon::ChainIcon;
use crate::ui::chains::{Chain, ChainFamily, truncate};
use crate::ui::collapsible::Collapsible;
use crate::ui::input::{InputEvent, TextInput};
use crate::ui::input_group::InputGroup;
use crate::ui::onchain::{Address, format_units, parse_units};
use crate::ui::qr_code::QrCode;
use crate::ui::toast::{Toast, Toaster, toast};
use crate::ui::toggle::ToggleSize;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

const MONO: &str = "Geist Mono";
/// How long the Copy button reads "Copied".
const COPIED_FOR: Duration = Duration::from_millis(1500);
/// Characters on each end of the address drawn in bold: what people check against the sender's
/// screen. A `0x` or `bc1q` prefix is the same on every address, so it doesn't count.
const COMPARE: usize = 6;
const QR_SIZE: f32 = 208.0;

const NETWORKS: [Chain; 5] = [
    Chain::Ethereum,
    Chain::Base,
    Chain::Arbitrum,
    Chain::Solana,
    Chain::Bitcoin,
];

// Sample addresses. All are fake and belong to no one: the EVM one is mostly zeros with a
// readable tail, the Solana one is base58 that spells a label, and the Bitcoin ones are bech32
// with valid checksums over witness programs of nineteen zero bytes and a counter.

/// One account serves every EVM chain, so Ethereum, Base and Arbitrum share it.
const EVM_ADDRESS: &str = "0x00000000000000000000000000000000000A11cE";
const SOLANA_ADDRESS: &str = "DemoRece1vexxxxxxxxxxxxxxxxxxxxxxxxxxxWa11et";
/// Bitcoin wallets derive a new address for every request, so payments can't be linked by
/// address. A real wallet derives these from its key; the demo walks this list.
const BITCOIN_ADDRESSES: [&str; 5] = [
    "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqpc02p7z",
    "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqzkulhsa",
    "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqrt2tzd0",
    "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqy2nujv2",
    "bc1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq9h9g83c",
];
/// Addresses already handed out when the demo opens, the last one current.
const BITCOIN_ISSUED: usize = 3;

pub struct ReceivePattern {
    network: usize,
    /// How many Bitcoin addresses have been handed out; the newest is the current one.
    bitcoin_issued: usize,
    history_open: bool,
    requesting: bool,
    amount: Option<Entity<TextInput>>,
    _amount_change: Option<Subscription>,
    copied: bool,
    copied_reset: Option<Task<()>>,
}

impl Default for ReceivePattern {
    fn default() -> Self {
        Self {
            network: 1,
            bitcoin_issued: BITCOIN_ISSUED,
            history_open: false,
            requesting: false,
            amount: None,
            _amount_change: None,
            copied: false,
            copied_reset: None,
        }
    }
}

/// The address to receive on for `chain`, EVM ones EIP-55 checksummed.
fn address_for(chain: Chain, bitcoin_issued: usize) -> String {
    match chain.family() {
        Some(ChainFamily::Solana) => SOLANA_ADDRESS.to_string(),
        Some(ChainFamily::Bitcoin) => BITCOIN_ADDRESSES[bitcoin_issued - 1].to_string(),
        _ => Address::parse(EVM_ADDRESS).map_or_else(|_| EVM_ADDRESS.to_string(), |a| a.checksummed()),
    }
}

/// The text the QR code holds: a payment URI in each chain's own scheme, so the scanning wallet
/// picks the right network instead of guessing from the address. `amount` is in base units.
fn payment_uri(chain: Chain, address: &str, amount: Option<u128>) -> String {
    match chain.family() {
        // Solana Pay: the amount is in SOL, as a decimal.
        Some(ChainFamily::Solana) => match amount {
            Some(units) => format!(
                "solana:{address}?amount={}",
                format_units(units, chain.native().decimals)
            ),
            None => format!("solana:{address}"),
        },
        // BIP-21. Scheme and bech32 address are uppercased because QR's alphanumeric mode holds
        // digits, capitals and `:` only, and packs them denser than bytes: the bare URI needs a
        // smaller symbol. That only pays off with no parameters, since `?` and `=` push the whole
        // string back to byte mode; parameter names stay lowercase as BIP-21 spells them.
        Some(ChainFamily::Bitcoin) => {
            let uri = format!("BITCOIN:{}", address.to_ascii_uppercase());
            match amount {
                Some(units) => format!("{uri}?amount={}", format_units(units, chain.native().decimals)),
                None => uri,
            }
        }
        // EIP-681: `@chain_id` names the network, and `value` is in wei, an integer.
        _ => {
            let chain_id = chain.evm_chain_id().unwrap_or(1);
            match amount {
                Some(wei) => format!("ethereum:{address}@{chain_id}?value={wei}"),
                None => format!("ethereum:{address}@{chain_id}"),
            }
        }
    }
}

/// Length of the prefix every address of this kind shares, left out of the bold head.
fn shared_prefix(address: &str) -> usize {
    let lower = address.get(..4).map(str::to_ascii_lowercase).unwrap_or_default();
    if lower == "bc1q" || lower == "bc1p" {
        4
    } else if lower.starts_with("0x") {
        2
    } else {
        0
    }
}

impl ReceivePattern {
    fn copy(&mut self, address: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(address.clone()));
        toast(Toast::new("Address copied").description(truncate(&address, 6, 6)), cx);
        self.copied = true;
        // Replacing the task drops, and so cancels, the reset from an earlier click.
        self.copied_reset = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            this.update(cx, |this, cx| {
                this.copied = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn new_bitcoin_address(&mut self, cx: &mut Context<Self>) {
        if self.bitcoin_issued < BITCOIN_ADDRESSES.len() {
            self.bitcoin_issued += 1;
            self.copied = false;
            toast(
                Toast::new("New address ready").description("Earlier addresses still receive."),
                cx,
            );
            cx.notify();
        }
    }
}

impl Render for ReceivePattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.amount.is_none() {
            let amount = cx.new(|cx| TextInput::new(cx).placeholder("0.00").bare());
            // The QR code follows the amount, so re-render on every edit.
            self._amount_change = Some(cx.subscribe(&amount, |_, _, _: &InputEvent, cx| cx.notify()));
            self.amount = Some(amount);
        }
        let Some(amount_input) = self.amount.clone() else {
            return div();
        };

        let theme = cx.theme().clone();
        let chain = NETWORKS[self.network];
        let native = chain.native();
        let address = address_for(chain, self.bitcoin_issued);

        // An amount is added to the URI only once it parses at the coin's decimals.
        let text = amount_input.read(cx).text();
        let parsed = (self.requesting && !text.trim().is_empty()).then(|| parse_units(text.trim(), native.decimals));
        let invalid = matches!(parsed, Some(Err(_)));
        let amount = parsed.and_then(Result::ok).filter(|&units| units > 0);
        amount_input.update(cx, |input, cx| input.set_invalid(invalid, cx));
        let uri = payment_uri(chain, &address, amount);

        let networks = NETWORKS.iter().fold(
            ToggleGroup::new("receive-network", ToggleGroupMode::Single)
                .size(ToggleSize::Sm)
                .spacing(px(2.0))
                .selected([self.network])
                .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                    // Pressing the active network would clear it; keep the last choice instead.
                    if let Some(&ix) = selected.first() {
                        this.network = ix;
                        this.copied = false;
                        cx.notify();
                    }
                })),
            |group, &chain| {
                group.item(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .child(ChainIcon::new(chain).size(px(16.0)))
                        .child(chain.name()),
                )
            },
        );

        // The whole address, wrapped as one run, with the ends people compare in bold.
        let prefix = shared_prefix(&address);
        let head = (prefix + COMPARE).min(address.len());
        let tail = address.len().saturating_sub(COMPARE).max(head);
        let strong = HighlightStyle {
            color: Some(theme.foreground),
            font_weight: Some(FontWeight::BOLD),
            ..Default::default()
        };
        let address_text = div()
            .w_full()
            .px_3()
            .py_2p5()
            .rounded(theme.radius)
            .bg(theme.muted)
            .font_family(MONO)
            .text_sm()
            .line_height(px(22.0))
            .text_color(theme.muted_foreground)
            .child(
                StyledText::new(SharedString::from(address.clone()))
                    .with_highlights(vec![(prefix..head, strong), (tail..address.len(), strong)]),
            );

        let copy = Button::new("copy-address", if self.copied { "Copied" } else { "Copy address" })
            .variant(ButtonVariant::Default)
            .leading(
                icon(if self.copied { CHECK } else { COPY })
                    .size(px(14.0))
                    .text_color(theme.primary_foreground),
            )
            .on_click(cx.listener({
                let address = address.clone();
                move |this, _, _, cx| this.copy(address.clone(), cx)
            }));
        let request = Button::new(
            "request-amount",
            if self.requesting {
                "Remove amount"
            } else {
                "Request amount"
            },
        )
        .variant(ButtonVariant::Outline)
        .leading(
            icon(if self.requesting { X } else { PLUS })
                .size(px(14.0))
                .text_color(theme.foreground),
        )
        .on_click(cx.listener(|this, _, window, cx| {
            this.requesting = !this.requesting;
            if let Some(input) = this.amount.clone() {
                if this.requesting {
                    let handle = input.read(cx).focus_handle(cx);
                    window.focus(&handle, cx);
                } else {
                    input.update(cx, |input, cx| input.set_text("", window, cx));
                }
            }
            cx.notify();
        }));

        let is_bitcoin = chain.family() == Some(ChainFamily::Bitcoin);
        let new_address = is_bitcoin.then(|| {
            Button::new("new-address", "New address")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .leading(icon(REFRESH_CCW).size(px(14.0)).text_color(theme.foreground))
                .disabled(self.bitcoin_issued >= BITCOIN_ADDRESSES.len())
                .on_click(cx.listener(|this, _, _, cx| this.new_bitcoin_address(cx)))
        });

        let amount_field = self.requesting.then(|| {
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Amount"))
                .child(
                    InputGroup::new(amount_input.clone())
                        .trailing(div().font_family(MONO).text_xs().child(native.symbol)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(if invalid {
                            theme.destructive
                        } else {
                            theme.muted_foreground
                        })
                        .child(if invalid {
                            format!("Enter an amount with up to {} decimals.", native.decimals)
                        } else if amount.is_some() {
                            "Added to the QR code. The sender can still change it.".to_string()
                        } else {
                            "The QR code asks the sender for this amount.".to_string()
                        }),
                )
        });

        // Earlier Bitcoin addresses keep working; listing them lets the user match a payment
        // that arrives on one.
        let history = is_bitcoin.then(|| {
            // Newest first, each with its index in the pool.
            let previous: Vec<(usize, &str)> = BITCOIN_ADDRESSES[..self.bitcoin_issued - 1]
                .iter()
                .copied()
                .enumerate()
                .rev()
                .collect();
            let count = previous.len();
            Collapsible::new("previous-addresses", self.history_open)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.history_open = *open;
                    cx.notify();
                }))
                .trigger(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .py_1()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(format!("Previous addresses ({count})"))
                        .child(
                            icon(if self.history_open { CHEVRON_DOWN } else { CHEVRON_RIGHT })
                                .size(px(14.0))
                                .text_color(theme.muted_foreground),
                        ),
                )
                .content(
                    div()
                        .flex()
                        .flex_col()
                        .pt_1()
                        .children(previous.into_iter().enumerate().map(|(ix, (issued, address))| {
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .py_1p5()
                                .when(ix > 0, |this| this.border_t_1().border_color(theme.border))
                                .child(
                                    div()
                                        .font_family(MONO)
                                        .text_xs()
                                        .text_color(theme.foreground)
                                        .child(truncate(address, 8, 6)),
                                )
                                .child(div().text_xs().text_color(theme.muted_foreground).child(
                                    // The sample's first addresses have been paid; ones made in
                                    // the demo have not.
                                    if issued < BITCOIN_ISSUED - 1 {
                                        "Received a payment"
                                    } else {
                                        "Not used yet"
                                    },
                                ))
                        })),
                )
        });

        div()
            .w(px(492.0))
            .child(
                Card::new()
                    .title("Receive")
                    .description("Scan with a wallet, or copy the address.")
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(networks)
                            .child(
                                div().flex().justify_center().child(
                                    div()
                                        .p_2()
                                        .rounded(theme.radius * 1.5)
                                        .border_1()
                                        .border_color(theme.border)
                                        .child(
                                            QrCode::new(uri.clone())
                                                .size(px(QR_SIZE))
                                                .logo(ChainIcon::new(chain).size(px(QR_SIZE / 7.0))),
                                        ),
                                ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .min_h(px(28.0))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .child(format!("Your {} address", chain.name())),
                                            )
                                            .children(new_address),
                                    )
                                    .child(address_text),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .p_2p5()
                                    .rounded(theme.radius)
                                    .border_1()
                                    .border_color(theme.border)
                                    .text_xs()
                                    .text_color(theme.foreground)
                                    .child(icon(TRIANGLE_ALERT).size(px(14.0)).text_color(theme.foreground))
                                    .child(format!("Only send assets on {} to this address.", chain.name())),
                            )
                            .child(div().flex().items_center().gap_2().child(copy).child(request))
                            .children(amount_field)
                            .children(history),
                    ),
            )
            .child(Toaster::new())
    }
}
