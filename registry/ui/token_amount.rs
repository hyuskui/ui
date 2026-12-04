//! Token amounts in and out: `TokenAmountInput`, a field that knows its token's decimals and
//! balance, and `TokenAmount`, a formatted read-only amount.
//!
//! ```ignore
//! let pay = cx.new(|cx| {
//!     TokenAmountInput::new("USDC", 6, window, cx)
//!         .chain(Chain::Base)
//!         .balance(1_250_000_000)
//!         .price(1.0)
//! });
//! cx.subscribe(&pay, |this, _, event: &TokenAmountEvent, cx| { /* ... */ }).detach();
//! ```

use gpui::{div, prelude::*, px, App, Context, Entity, EventEmitter, FontWeight, SharedString, Subscription, Window};

use crate::ui::chains::Chain;
use crate::ui::onchain::{format_amount, format_units, group_thousands, parse_units};
use crate::theme::ActiveTheme;
use crate::ui::asset_icon::AssetIcon;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::input::{InputEvent, TextInput};
use crate::ui::input_group::InputGroup;

/// Fraction digits shown for balances: enough for a stablecoin's cents and an ETH dust amount
/// without filling the row.
const BALANCE_FRAC: u8 = 6;

#[derive(Clone, Debug, PartialEq)]
pub enum TokenAmountEvent {
    /// The amount changed. `None` while the field is empty or holds only a `.`.
    Change(Option<u128>),
}

/// An amount field for one token. It refuses keystrokes the token can't represent (letters, a
/// second `.`, more fraction digits than `decimals`) by putting back the last valid text, shows
/// the fiat value as you type, and offers the balance with a Max button. Going over the balance
/// turns the field destructive with "Not enough <TICKER>".
///
/// `TextInput` reports edits after they happen, so a refused keystroke appears for a frame and
/// the cursor moves to the end when the text is put back.
pub struct TokenAmountInput {
    input: Entity<TextInput>,
    ticker: SharedString,
    decimals: u8,
    chain: Option<Chain>,
    balance: Option<u128>,
    price: Option<f64>,
    /// What the field held after the last accepted edit, restored when an edit is refused.
    accepted: SharedString,
    _subscription: Subscription,
}

impl TokenAmountInput {
    pub fn new(ticker: impl Into<SharedString>, decimals: u8, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextInput::new(cx).placeholder("0").bare());
        let subscription = cx.subscribe_in(&input, window, Self::on_input);
        Self {
            input,
            ticker: ticker.into(),
            decimals,
            chain: None,
            balance: None,
            price: None,
            accepted: SharedString::default(),
            _subscription: subscription,
        }
    }

    /// The chain the token is on, shown as a badge on its icon.
    pub fn chain(mut self, chain: Chain) -> Self {
        self.chain = Some(chain);
        self
    }

    /// The spendable balance in raw units, which enables Max and the over-balance error.
    pub fn balance(mut self, balance: u128) -> Self {
        self.balance = Some(balance);
        self
    }

    /// The token's fiat price, for the "≈ $…" estimate under the field.
    pub fn price(mut self, price: f64) -> Self {
        self.price = Some(price);
        self
    }

    pub fn set_balance(&mut self, balance: Option<u128>, cx: &mut Context<Self>) {
        self.balance = balance;
        self.sync_invalid(cx);
        cx.notify();
    }

    pub fn set_price(&mut self, price: Option<f64>, cx: &mut Context<Self>) {
        self.price = price;
        cx.notify();
    }

    /// The amount in raw units, or `None` while the field is empty.
    pub fn amount(&self) -> Option<u128> {
        parse_units(&self.accepted, self.decimals).ok()
    }

    /// The amount is more than the balance.
    pub fn is_insufficient(&self) -> bool {
        matches!((self.amount(), self.balance), (Some(amount), Some(balance)) if amount > balance)
    }

    /// Fills in the whole balance, unrounded, so it parses back to exactly the balance.
    pub fn set_max(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(balance) = self.balance {
            let text = format_units(balance, self.decimals);
            self.input.update(cx, |input, cx| input.set_text(text, window, cx));
        }
    }

    fn on_input(&mut self, input: &Entity<TextInput>, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        let InputEvent::Change(text) = event else {
            return;
        };
        if !is_partial_amount(text, self.decimals) {
            let accepted = self.accepted.clone();
            input.update(cx, |input, cx| input.set_text(accepted, window, cx));
            return;
        }
        if *text == self.accepted {
            return;
        }
        self.accepted = text.clone();
        self.sync_invalid(cx);
        cx.emit(TokenAmountEvent::Change(self.amount()));
        cx.notify();
    }

    fn sync_invalid(&mut self, cx: &mut Context<Self>) {
        let invalid = self.is_insufficient();
        self.input.update(cx, |input, cx| input.set_invalid(invalid, cx));
    }
}

impl EventEmitter<TokenAmountEvent> for TokenAmountInput {}

impl Render for TokenAmountInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (foreground, muted_fg, destructive) = (theme.foreground, theme.muted_foreground, theme.destructive);
        let insufficient = self.is_insufficient();

        let fiat = self.price.map(|price| {
            let amount = self.accepted.parse::<f64>().unwrap_or(0.0);
            format!("≈ {}", format_usd(amount * price))
        });
        let balance = self.balance.map(|balance| {
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(format!(
                    "Balance: {} {}",
                    format_amount(balance, self.decimals, BALANCE_FRAC),
                    self.ticker
                ))
                .child(
                    Button::new("max", "Max")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_click(cx.listener(|this, _, window, cx| this.set_max(window, cx))),
                )
        });

        let group = InputGroup::new(self.input.clone())
            .leading(
                AssetIcon::new(self.ticker.clone())
                    .size(px(20.0))
                    .when_some(self.chain, AssetIcon::chain),
            )
            .trailing(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(foreground)
                    .child(self.ticker.clone()),
            )
            .block_end(div().child(fiat.unwrap_or_default()))
            .block_end(div().children(balance));

        div()
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .child(group)
            .when(insufficient, |this| {
                this.child(
                    div()
                        .text_sm()
                        .text_color(destructive)
                        .child(format!("Not enough {}", self.ticker)),
                )
            })
            .text_color(muted_fg)
    }
}

/// What a field may hold while the user is still typing: empty, a lone `.`, or a number with no
/// more fraction digits than the token has.
fn is_partial_amount(text: &str, decimals: u8) -> bool {
    text.is_empty() || text == "." || (!text.contains(char::is_whitespace) && parse_units(text, decimals).is_ok())
}

/// Dollars with cents and thousands separators; amounts under a cent say so instead of `$0.00`.
fn format_usd(value: f64) -> String {
    if value > 0.0 && value < 0.01 {
        return "< $0.01".to_string();
    }
    let fixed = format!("{value:.2}");
    let (int, cents) = fixed.split_once('.').unwrap_or((&fixed, "00"));
    format!("${}.{cents}", group_thousands(int))
}

/// A read-only token amount: `1,234.56 USDC`, with an optional asset icon and fiat value. Digits
/// past `max_frac` are cut, never rounded up, so a balance is never shown as more than it is.
#[derive(IntoElement)]
pub struct TokenAmount {
    raw: u128,
    decimals: u8,
    ticker: SharedString,
    chain: Option<Chain>,
    max_frac: u8,
    price: Option<f64>,
    icon: bool,
}

impl TokenAmount {
    /// `raw` in the token's smallest unit: `TokenAmount::new(1_500_000, 6, "USDC")` is 1.5 USDC.
    pub fn new(raw: u128, decimals: u8, ticker: impl Into<SharedString>) -> Self {
        Self {
            raw,
            decimals,
            ticker: ticker.into(),
            chain: None,
            max_frac: 4,
            price: None,
            icon: false,
        }
    }

    pub fn chain(mut self, chain: Chain) -> Self {
        self.chain = Some(chain);
        self
    }

    /// Fraction digits to show at most. Defaults to 4.
    pub fn max_frac(mut self, max_frac: u8) -> Self {
        self.max_frac = max_frac;
        self
    }

    /// The token's fiat price, which adds the fiat value underneath.
    pub fn price(mut self, price: f64) -> Self {
        self.price = Some(price);
        self
    }

    /// Shows the token's `AssetIcon` before the amount.
    pub fn icon(mut self, icon: bool) -> Self {
        self.icon = icon;
        self
    }
}

impl RenderOnce for TokenAmount {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        // Rounds down, and shows a dust balance as <0.0001 rather than an empty one.
        let shown = format_amount(self.raw, self.decimals, self.max_frac);
        let fiat = self.price.map(|price| {
            let amount = self.raw as f64 / 10f64.powi(self.decimals as i32);
            format_usd(amount * price)
        });
        let icon_size = if fiat.is_some() { px(32.0) } else { px(20.0) };

        div()
            .flex()
            .items_center()
            .gap_2()
            .when(self.icon, |this| {
                this.child(
                    AssetIcon::new(self.ticker.clone())
                        .size(icon_size)
                        .when_some(self.chain, AssetIcon::chain),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.foreground)
                            .child(format!("{shown} {}", self.ticker)),
                    )
                    .children(fiat.map(|fiat| div().text_xs().text_color(theme.muted_foreground).child(fiat))),
            )
    }
}
