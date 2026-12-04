use gpui::{div, prelude::*, px, App, Window};

use crate::ui::chains::Chain;
use crate::ui::token_amount::{TokenAmount, TokenAmountInput};

pub fn token_amount_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Try typing a seventh decimal, or more than the balance.
    let pay = window.use_keyed_state("pay", cx, |window, cx| {
        TokenAmountInput::new("USDC", 6, window, cx)
            .chain(Chain::Base)
            .balance(1_250_500_000)
            .price(1.0)
    });
    let receive = window.use_keyed_state("receive", cx, |window, cx| {
        TokenAmountInput::new("ETH", 18, window, cx)
            .chain(Chain::Arbitrum)
            .balance(420_000_000_000_000_000)
            .price(3_150.25)
    });

    div()
        .w(px(360.0))
        .flex()
        .flex_col()
        .gap_4()
        .child(pay)
        .child(receive)
        // Read-only amounts: cut, never rounded up, with a dust amount shown as such.
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    TokenAmount::new(5_000_000, 8, "BTC")
                        .icon(true)
                        .chain(Chain::Bitcoin)
                        .price(97_000.0),
                )
                .child(
                    TokenAmount::new(1_999_999_999, 9, "SOL")
                        .icon(true)
                        .chain(Chain::Solana)
                        .price(180.0),
                )
                .child(TokenAmount::new(42, 18, "ETH").icon(true)),
        )
}
