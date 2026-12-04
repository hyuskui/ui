use gpui::{div, img, prelude::*, px, App, Hsla, Pixels, SharedString, SharedUri, Window};

use crate::ui::chains::Chain;
use crate::theme::ActiveTheme;
use crate::ui::chain_icon::ChainIcon;
use crate::ui::coin_icon::{letter_tile, CoinIcon};

/// The badge's share of the icon: big enough to recognize at 20px, small enough not to cover
/// the coin.
const BADGE_SCALE: f32 = 0.4;

/// The standard way to show an asset: the coin's logo with the chain it lives on as a badge at
/// the bottom right, because USDC on Base and USDC on Ethereum are different tokens.
///
/// ```ignore
/// AssetIcon::new("USDC").chain(Chain::Base).size(px(32.0))
/// AssetIcon::image("https://…/logo.png", "PEPE").chain(Chain::Ethereum)
/// ```
#[derive(IntoElement)]
pub struct AssetIcon {
    symbol: SharedString,
    src: Option<SharedUri>,
    chain: Option<Chain>,
    size: Pixels,
    ring: Option<Hsla>,
}

impl AssetIcon {
    /// A coin with a known mark, or its first letter.
    pub fn new(ticker: impl Into<SharedString>) -> Self {
        Self {
            symbol: ticker.into(),
            src: None,
            chain: None,
            size: px(32.0),
            ring: None,
        }
    }

    /// Any token's logo from a URL or path. `symbol`'s first letter shows while the image
    /// loads and if it fails.
    pub fn image(src: impl Into<SharedUri>, symbol: impl Into<SharedString>) -> Self {
        Self {
            src: Some(src.into()),
            ..Self::new(symbol)
        }
    }

    pub fn chain(mut self, chain: Chain) -> Self {
        self.chain = Some(chain);
        self
    }

    /// 20, 24, 32, 40 and 56px are the sizes it is tuned for. Defaults to 32px.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// The ring that separates the badge from the coin. Match it to the surface the icon sits
    /// on (a card, a popover); defaults to the theme background.
    pub fn ring_color(mut self, color: impl Into<Hsla>) -> Self {
        self.ring = Some(color.into());
        self
    }
}

impl RenderOnce for AssetIcon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = self.size;
        let theme = cx.theme().clone();
        let ring_color = self.ring.unwrap_or(theme.background);

        let coin = match self.src {
            Some(src) => {
                let symbol = self.symbol;
                // GPUI's overflow_hidden does not clip to rounded corners, so round the image too.
                img(src)
                    .flex_none()
                    .size(size)
                    .rounded_full()
                    .with_fallback(move || letter_tile(&symbol, size, size / 2.0, &theme).into_any_element())
                    .into_any_element()
            }
            None => CoinIcon::new(self.symbol).size(size).into_any_element(),
        };

        let badge = self.chain.map(|chain| {
            let badge = (size * BADGE_SCALE).round();
            // 1px at 20px up to 3px at 56px: thin enough not to eat the badge.
            let ring = (size * 0.06).round().max(px(1.0));
            // The badge hangs a little past the corner, so it reads as attached rather than inset.
            let overhang = ring + (size * 0.04).round();
            div()
                .absolute()
                .right(-overhang)
                .bottom(-overhang)
                .p(ring)
                .rounded(badge / 4.0 + ring)
                .bg(ring_color)
                .child(ChainIcon::new(chain).size(badge))
        });

        div().relative().flex_none().size(size).child(coin).children(badge)
    }
}
