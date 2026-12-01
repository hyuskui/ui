//! Order Book - Live
//!
//! Sizes update every 1.4 seconds and the levels that changed flash.
//! @order 2

use gpui::{div, prelude::*, App, Window};

use crate::ui::chart::{Book, OrderBook};

pub fn chart_orderbook_live(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let book = Book::sample(245.85, 90_210, 9, None, 820.0);
    div().size_full().child(OrderBook::new("orderbook-live", book).symbol("SOL").live(true))
}
