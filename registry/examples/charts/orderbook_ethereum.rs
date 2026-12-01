//! Order Book - Ethereum
//!
//! An ETH book with a 40-cent tick.
//! @order 3

use gpui::{div, prelude::*, App, Window};

use crate::ui::chart::{Book, OrderBook};

pub fn chart_orderbook_ethereum(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let book = Book::sample(3_842.6, 55_318, 9, Some(0.4), 140.0);
    div().size_full().child(OrderBook::new("orderbook-ethereum", book).symbol("ETH"))
}
