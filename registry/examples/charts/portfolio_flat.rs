//! Portfolio Chart - Flat
//!
//! Value against basis alone, without the drawdown strip, over six months.
//! @order 2

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::chart::{sample_portfolio, PortfolioChart};

pub fn chart_portfolio_flat(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div().size_full().child(
        div()
            .p(px(24.0))
            .rounded(theme.radius * 1.5)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .child(
                PortfolioChart::new("portfolio-flat", sample_portfolio(31_337, 42_000.0))
                    .drawdown(false)
                    .default_range("6M")
                    .height(px(300.0)),
            ),
    )
}
