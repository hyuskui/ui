use gpui::{div, prelude::*, px, App, Window};

use crate::ui::chains::Chain;
use crate::theme::ActiveTheme;
use crate::ui::asset_icon::AssetIcon;

const PAIRS: [(&str, Chain); 8] = [
    ("USDC", Chain::Base),
    ("ETH", Chain::Arbitrum),
    ("USDT", Chain::Tron),
    ("ETH", Chain::Optimism),
    ("POL", Chain::Polygon),
    ("SOL", Chain::Solana),
    ("WBTC", Chain::Ethereum),
    ("BTC", Chain::Bitcoin),
];

pub fn asset_icon_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let (muted, card, border) = (theme.muted_foreground, theme.card, theme.border);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_8()
        // Every size it is tuned for.
        .child(div().flex().items_end().gap_5().children(
            [20.0, 24.0, 32.0, 40.0, 56.0].map(|size| AssetIcon::new("USDC").chain(Chain::Base).size(px(size))),
        ))
        .child(
            div()
                .grid()
                .grid_cols(4)
                .gap_x_8()
                .gap_y_4()
                .children(PAIRS.map(|(ticker, chain)| {
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .child(AssetIcon::new(ticker).chain(chain))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(format!("{ticker} · {}", chain.name())),
                        )
                })),
        )
        // On a card, the ring takes the card's color so the badge still reads as cut out.
        .child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(border)
                .bg(card)
                .child(AssetIcon::new("ETH").chain(Chain::Base).ring_color(card))
                .child(AssetIcon::new("UNI").chain(Chain::Unichain).ring_color(card))
                // A logo that fails to load falls back to its letter.
                .child(
                    AssetIcon::image("https://example.invalid/token.png", "PEPE")
                        .chain(Chain::Ethereum)
                        .ring_color(card),
                ),
        )
}
