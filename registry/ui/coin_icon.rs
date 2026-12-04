use gpui::{div, prelude::*, px, rgb, svg, AnyElement, App, Div, FontWeight, Hsla, Pixels, SharedString, Window};

use crate::ui::crypto_icons::{coin_icon, Mark};
use crate::theme::{ActiveTheme, Theme};

/// How much of the tile a mark covers, leaving the brand color as a margin around it.
const MARK_SCALE: f32 = 0.6;
/// A disc-shaped mark sits a little larger on a square tile, where corners frame it.
const CIRCLED_SCALE: f32 = 0.72;

/// A coin's logo: its mark on a circle in the brand color, like wallets and exchanges show it.
/// Tickers without a mark get their first letter on the muted color, so a list of assets never
/// has gaps.
#[derive(IntoElement)]
pub struct CoinIcon {
    ticker: SharedString,
    size: Pixels,
    mono: bool,
}

impl CoinIcon {
    /// A ticker such as `"USDC"`, in any case.
    pub fn new(ticker: impl Into<SharedString>) -> Self {
        Self {
            ticker: ticker.into(),
            size: px(24.0),
            mono: false,
        }
    }

    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Draws the mark alone in the text color, for dense tables and monochrome UIs.
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
}

impl RenderOnce for CoinIcon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = self.size;
        match coin_icon(&self.ticker) {
            Some(mark) => mark_tile(mark, size, size / 2.0, self.mono, cx),
            None => letter_tile(&self.ticker, size, size / 2.0, cx.theme()).into_any_element(),
        }
    }
}

/// A brand mark on its color in a tile of `size` with corner `radius` (`size / 2` for a circle).
/// `ChainIcon` uses it for its rounded squares.
pub fn mark_tile(mark: &'static Mark, size: Pixels, radius: Pixels, mono: bool, cx: &App) -> AnyElement {
    let brand: Hsla = rgb(mark.color).into();
    let ink: Hsla = rgb(mark.ink()).into();
    let glyph = |scale: f32, color: Hsla| svg().data(mark.svg).flex_none().size(size * scale).text_color(color);
    let tile = div().flex_none().size(size).flex().items_center().justify_center();

    if mono {
        let scale = if mark.circled { 1.0 } else { 0.8 };
        return tile.child(glyph(scale, cx.theme().foreground)).into_any_element();
    }
    if mark.plain {
        return tile.rounded(radius).bg(brand).into_any_element();
    }
    if mark.circled && radius >= size / 2.0 {
        // The mark is already the disc: draw it in the brand color over a smaller disc of ink, so
        // the cut-out glyph shows in the ink color. The inset keeps the ink from fringing the edge.
        return tile
            .relative()
            .child(div().absolute().inset(size * 0.1).rounded_full().bg(ink))
            .child(glyph(1.0, brand).absolute().top_0().left_0())
            .into_any_element();
    }
    let scale = if mark.circled { CIRCLED_SCALE } else { MARK_SCALE };
    tile.rounded(radius)
        .bg(brand)
        .child(glyph(scale, ink))
        .into_any_element()
}

/// The first letter of `label` on the muted color, for assets and chains without a mark.
pub fn letter_tile(label: &str, size: Pixels, radius: Pixels, theme: &Theme) -> Div {
    let letter: String = label
        .chars()
        .find(|c| c.is_alphanumeric())
        .into_iter()
        .flat_map(char::to_uppercase)
        .collect();
    div()
        .flex_none()
        .size(size)
        .rounded(radius)
        .bg(theme.muted)
        .flex()
        .items_center()
        .justify_center()
        .text_color(theme.muted_foreground)
        // Scales with the tile: Avatar's text_xs/text_sm steps can't fit an 8px chain badge.
        .text_size(size * 0.45)
        .line_height(size)
        .font_weight(FontWeight::SEMIBOLD)
        .child(letter)
}
