use gpui::{div, prelude::*};

use crate::ui::address::{Address, AddressSize, AddressTruncation};

/// vitalik.eth, the EIP-55 checksum form.
const VITALIK: &str = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";

pub fn address_demo() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(Address::new("named", VITALIK).name("vitalik.eth"))
        .child(Address::new("short", VITALIK))
        .child(Address::new("medium", VITALIK).truncation(AddressTruncation::Medium))
        .child(
            Address::new("full", VITALIK)
                .truncation(AddressTruncation::Full)
                .size(AddressSize::Sm),
        )
        // Sizes, with an example address from the EIP-55 spec.
        .child(
            div()
                .flex()
                .items_center()
                .gap_6()
                .child(Address::new("sm", "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed").size(AddressSize::Sm))
                .child(Address::new("md", "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"))
                .child(Address::new("lg", "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB").size(AddressSize::Lg)),
        )
        // Bitcoin and Solana addresses keep their own prefixes and casing.
        .child(
            div()
                .flex()
                .items_center()
                .gap_6()
                .child(
                    Address::new(
                        "taproot",
                        "bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqzk5jj0",
                    )
                    .identicon(false),
                )
                .child(Address::new("solana", "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").identicon(false)),
        )
}
