use gpui::{div, prelude::*, px, rgb, App, Window};

use crate::icons::{icon, WALLET};
use crate::theme::ActiveTheme;
use crate::ui::qr_code::QrCode;

// Sample addresses only: the zero address, and the BIP-173 example address. Don't send funds.
const ETHEREUM: &str = "ethereum:0x0000000000000000000000000000000000000000@8453";
// Uppercase so the bare BIP-21 URI encodes in alphanumeric mode.
const BITCOIN: &str = "BITCOIN:BC1QW508D6QEJXTDG4Y5R3ZARVARY0C5XW7KV8F3T4";

pub fn qr_code_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme().clone();
    let caption = |title: &'static str, detail: &'static str| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_0p5()
            .child(div().text_sm().font_weight(gpui::FontWeight::MEDIUM).child(title))
            .child(div().text_xs().text_color(theme.muted_foreground).child(detail))
    };

    let bitcoin_logo = div()
        .size_full()
        .rounded_full()
        .bg(rgb(0xF7931A))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(WALLET).size(px(14.0)).text_color(gpui::white()));

    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap_8()
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .child(QrCode::new(ETHEREUM).size(px(176.0)))
                .child(caption("Base", "0x0000…0000")),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .child(QrCode::new(BITCOIN).size(px(176.0)).logo(bitcoin_logo))
                .child(caption("Bitcoin", "bc1qw5…f3t4")),
        )
}
