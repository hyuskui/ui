use gpui::{div, prelude::*};

use crate::ui::chains::Chain;
use crate::ui::tx_hash::{TxHash, TxStatus, TxStatusBadge};

/// A made-up hash (the Keccak-256 of "hyuskui"), so its explorer link finds nothing.
const SAMPLE_HASH: &str = "0x9ec1b5b987d4df9608ac8901119cc915e77e0848714ee6cba8d106f6c84f4058";
/// The Bitcoin genesis block's coinbase transaction.
const GENESIS_TXID: &str = "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b";

pub fn tx_hash_demo() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(TxHash::new("swap", SAMPLE_HASH).chain(Chain::Base))
                .child(TxStatusBadge::new(TxStatus::Success)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(TxHash::new("genesis", GENESIS_TXID).chain(Chain::Bitcoin))
                .child(TxStatusBadge::new(TxStatus::Success)),
        )
        // Without a chain there is no explorer to link to.
        .child(TxHash::new("plain", SAMPLE_HASH).truncate(10, 8))
        .child(
            div().flex().flex_wrap().gap_2().children(
                [
                    TxStatus::Pending,
                    TxStatus::Success,
                    TxStatus::Reverted,
                    TxStatus::Dropped,
                    TxStatus::Replaced,
                ]
                .map(TxStatusBadge::new),
            ),
        )
}
