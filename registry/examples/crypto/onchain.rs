//! Onchain
//!
//! The math under every crypto element: EIP-55 checksummed addresses, token amounts kept as
//! integer base units with their decimals, and basis points. Type an address or an amount to see
//! it parsed and formatted.
//! @order 0
//! @height 420

use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::onchain::{format_units, parse_units, Address};
use crate::ui::tabs::Tabs;

/// Sample tokens with their real decimals. The demo touches no chain.
const TOKENS: [(&str, u8); 3] = [("ETH", 18), ("USDC", 6), ("WBTC", 8)];

/// Type an address to check its EIP-55 checksum, or an amount to see it in base units.
#[derive(Default)]
pub struct OnchainDemo {
    token: usize,
}

impl Render for OnchainDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Keyed state redraws this view on every keystroke, so the results follow the text.
        let address = window.use_keyed_state("onchain-address", cx, |_, cx| {
            TextInput::new(cx).default_value("0x00000000000000000000000000000000000a11ce")
        });
        let amount = window.use_keyed_state("onchain-amount", cx, |_, cx| {
            TextInput::new(cx).default_value("1.5")
        });
        let theme = cx.theme().clone();
        let (symbol, decimals) = TOKENS[self.token];

        let address_text = address.read(cx).text();
        let (address_badge, address_note) = match Address::parse(&address_text) {
            Ok(parsed) if parsed.checksummed() == address_text.as_ref() => {
                (Badge::new("Checksummed").variant(BadgeVariant::Secondary), parsed.short())
            }
            Ok(parsed) => (Badge::new("No checksum").variant(BadgeVariant::Outline), parsed.to_string()),
            Err(error) => (Badge::new("Invalid").variant(BadgeVariant::Destructive), error.to_string()),
        };

        let amount_text = amount.read(cx).text();
        let (amount_badge, amount_note) = match parse_units(&amount_text, decimals) {
            Ok(units) => (
                Badge::new(format!("{units} base units")).variant(BadgeVariant::Secondary),
                format!("{} {symbol}", format_units(units, decimals)),
            ),
            Err(error) => (Badge::new("Invalid").variant(BadgeVariant::Destructive), error.to_string()),
        };

        let result = |badge: Badge, note: String| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .min_w_0()
                .child(badge)
                .child(div().min_w_0().truncate().text_xs().font_family("Geist Mono").text_color(theme.muted_foreground).child(note))
        };

        div()
            .w(px(480.0))
            .flex()
            .flex_col()
            .gap_6()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Field::new().label("Address").child(address))
                    .child(result(address_badge, address_note)),
            )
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
                            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Amount"))
                            .child(
                                TOKENS.iter().fold(
                                    Tabs::new("onchain-token", self.token).on_select(cx.listener(
                                        |this, ix: &usize, _, cx| {
                                            this.token = *ix;
                                            cx.notify();
                                        },
                                    )),
                                    |tabs, (symbol, _)| tabs.tab(*symbol),
                                ),
                            ),
                    )
                    .child(amount)
                    .child(result(amount_badge, amount_note)),
            )
    }
}
