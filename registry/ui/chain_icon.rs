use gpui::{prelude::*, px, App, Pixels, Window};

use crate::ui::chains::Chain;
use crate::ui::crypto_icons::chain_icon;
use crate::theme::ActiveTheme;
use crate::ui::coin_icon::{letter_tile, mark_tile};

/// A chain's logo on a rounded square in its brand color. The square tells a chain apart from a
/// coin's circle, which matters when Ethereum the network and ETH the coin sit side by side.
/// Chains without a mark get their first letter on the muted color.
#[derive(IntoElement)]
pub struct ChainIcon {
    chain: Chain,
    size: Pixels,
    mono: bool,
}

impl ChainIcon {
    pub fn new(chain: Chain) -> Self {
        Self {
            chain,
            size: px(24.0),
            mono: false,
        }
    }

    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Draws the mark alone in the text color.
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
}

impl RenderOnce for ChainIcon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (size, radius) = (self.size, self.size / 4.0);
        match chain_icon(self.chain) {
            Some(mark) => mark_tile(mark, size, radius, self.mono, cx),
            None => letter_tile(self.chain.name(), size, radius, cx.theme()).into_any_element(),
        }
    }
}
