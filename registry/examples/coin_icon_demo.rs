use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::coin_icon::CoinIcon;

/// stETH has no mark in either icon source, so it shows the lettered fallback.
const COINS: [&str; 20] = [
    "BTC", "ETH", "SOL", "USDC", "USDT", "BNB", "XRP", "DOGE", "ADA", "TRX", "AVAX", "LINK", "TON", "DOT", "LTC",
    "SUI", "POL", "DAI", "WBTC", "stETH",
];

pub fn coin_icon_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_8()
        .child(
            div()
                .grid()
                .grid_cols(10)
                .gap_x_4()
                .gap_y_3()
                .children(COINS.map(|ticker| {
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .child(CoinIcon::new(ticker).size(px(32.0)))
                        .child(div().text_xs().text_color(muted).child(ticker))
                })),
        )
        // Monochrome, in the text color.
        .child(
            div()
                .flex()
                .gap_3()
                .children(COINS[..8].iter().map(|ticker| CoinIcon::new(*ticker).mono())),
        )
        // Sizes.
        .child(
            div()
                .flex()
                .items_end()
                .gap_3()
                .children([16.0, 20.0, 24.0, 32.0, 40.0, 56.0].map(|size| CoinIcon::new("BTC").size(px(size)))),
        )
}
