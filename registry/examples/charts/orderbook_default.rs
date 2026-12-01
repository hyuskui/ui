//! Order Book
//!
//! A trading ladder with cumulative depth bars and a spread row. Hover a level to see the depth
//! out to it.
//! @order 1

use gpui::{div, prelude::*, App, Window};

use crate::ui::chart::{Book, OrderBook};

pub fn chart_orderbook_default(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    // A seeded sample book; pass your own with `Book::new(mid, bids, asks)`.
    let book = Book::sample(245.85, 90_210, 9, None, 820.0);
    div().size_full().child(OrderBook::new("orderbook-default", book).symbol("SOL"))
}
