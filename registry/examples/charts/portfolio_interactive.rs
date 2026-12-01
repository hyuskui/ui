//! Portfolio Chart
//!
//! Account value against cost basis, with the drawdown from the running peak shaded
//! underneath. Pick a range, or hover to read out any day.
//! @order 1

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::chart::{sample_portfolio, PortfolioChart};

pub fn chart_portfolio_interactive(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div().size_full().child(
        div()
            .p(px(24.0))
            .rounded(theme.radius * 1.5)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .child(PortfolioChart::new("portfolio-interactive", sample_portfolio(31_337, 42_000.0)).height(px(340.0))),
    )
}
