use std::time::Duration;

use gpui::{div, prelude::*, px, svg, App, ClipboardItem, Context, ElementId, SharedString, Task, Window};

use crate::ui::chains::{truncate, Chain};
use crate::icons::{ARROW_UP_RIGHT, CHECK, CIRCLE_CHECK, CIRCLE_MINUS, CIRCLE_X, COPY, REFRESH_CCW};
use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::spinner::{Spinner, SpinnerSize};

const MONO: &str = "Geist Mono";
const COPIED_FOR: Duration = Duration::from_millis(1200);

/// The copy button's check is a moment of feedback the app has no reason to own, and it needs a
/// timer to reset, so it lives here.
#[derive(Default)]
struct CopyState {
    copied: bool,
    reset: Option<Task<()>>,
}

impl CopyState {
    fn copied(&mut self, cx: &mut Context<Self>) {
        self.copied = true;
        cx.notify();
        // Replacing the task drops, and so cancels, the reset from an earlier click.
        self.reset = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            this.update(cx, |state, cx| {
                state.copied = false;
                cx.notify();
            })
            .ok();
        }));
    }
}

/// A transaction hash, Solana signature or Bitcoin txid, shortened, with a copy button and a
/// link to the chain's block explorer.
///
/// ```ignore
/// TxHash::new("swap-tx", "0x5c50…").chain(Chain::Base)
/// ```
#[derive(IntoElement)]
pub struct TxHash {
    id: ElementId,
    hash: SharedString,
    chain: Option<Chain>,
    /// Characters kept before and after the ellipsis; `None` shows the whole hash.
    truncation: Option<(usize, usize)>,
}

impl TxHash {
    pub fn new(id: impl Into<ElementId>, hash: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            hash: hash.into(),
            chain: None,
            truncation: Some((6, 4)),
        }
    }

    /// The chain the transaction is on, which adds a link to its explorer page.
    pub fn chain(mut self, chain: Chain) -> Self {
        self.chain = Some(chain);
        self
    }

    /// Characters kept on each side of the ellipsis, after any `0x`. Defaults to 6 and 4.
    pub fn truncate(mut self, head: usize, tail: usize) -> Self {
        self.truncation = Some((head, tail));
        self
    }

    /// Shows the whole hash.
    pub fn full(mut self) -> Self {
        self.truncation = None;
        self
    }
}

impl RenderOnce for TxHash {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| CopyState::default());
        let copied = state.read(cx).copied;
        let theme = cx.theme();
        let (muted_fg, accent, radius) = (theme.muted_foreground, theme.accent, theme.radius);

        let icon_button = |id: &'static str, icon: &'static [u8]| {
            div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(24.0))
                .rounded(radius)
                .cursor_pointer()
                .hover(move |style| style.bg(accent))
                .child(svg().data(icon).flex_none().size(px(14.0)).text_color(muted_fg))
        };

        let hash = self.hash.clone();
        let copy = icon_button("copy", if copied { CHECK } else { COPY }).on_click(move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(hash.to_string()));
            state.update(cx, |state, cx| state.copied(cx));
        });
        let link = self.chain.map(|chain| {
            let url = chain.tx_url(&self.hash);
            icon_button("explorer", ARROW_UP_RIGHT).on_click(move |_, _, cx| cx.open_url(&url))
        });

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_1()
            .min_w_0()
            .child(
                div()
                    .font_family(MONO)
                    .text_sm()
                    .text_color(theme.foreground)
                    .mr_1()
                    .child(match self.truncation {
                        Some((head, tail)) => truncate(&self.hash, head, tail).into(),
                        None => self.hash.clone(),
                    }),
            )
            .child(copy)
            .children(link)
    }
}

/// Where a transaction is in its life, from broadcast to final.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TxStatus {
    /// Broadcast but not yet in a block.
    #[default]
    Pending,
    /// Included and executed.
    Success,
    /// Included, but execution failed; the fee was still paid.
    Reverted,
    /// Left the mempool without being included.
    Dropped,
    /// Superseded by another transaction with the same nonce, such as a speed-up or cancel.
    Replaced,
}

impl TxStatus {
    pub fn label(self) -> &'static str {
        match self {
            TxStatus::Pending => "Pending",
            TxStatus::Success => "Success",
            TxStatus::Reverted => "Reverted",
            TxStatus::Dropped => "Dropped",
            TxStatus::Replaced => "Replaced",
        }
    }
}

/// A `Badge` for a transaction's status. The theme has no success color, so statuses differ by
/// variant and icon: a spinner while pending, a destructive badge when reverted.
#[derive(IntoElement)]
pub struct TxStatusBadge {
    status: TxStatus,
}

impl TxStatusBadge {
    pub fn new(status: TxStatus) -> Self {
        Self { status }
    }
}

impl RenderOnce for TxStatusBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let icon = |data: &'static [u8], color| svg().data(data).flex_none().size(px(12.0)).text_color(color);
        let badge = Badge::new(self.status.label());
        match self.status {
            TxStatus::Pending => badge
                .variant(BadgeVariant::Secondary)
                .leading(Spinner::new().size(SpinnerSize::Sm).color(theme.secondary_foreground)),
            TxStatus::Success => badge
                .variant(BadgeVariant::Outline)
                .leading(icon(CIRCLE_CHECK, theme.foreground)),
            TxStatus::Reverted => badge
                .variant(BadgeVariant::Destructive)
                .leading(icon(CIRCLE_X, theme.destructive_foreground)),
            TxStatus::Dropped => badge
                .variant(BadgeVariant::Outline)
                .text_color(theme.muted_foreground)
                .leading(icon(CIRCLE_MINUS, theme.muted_foreground)),
            TxStatus::Replaced => badge
                .variant(BadgeVariant::Outline)
                .text_color(theme.muted_foreground)
                .leading(icon(REFRESH_CCW, theme.muted_foreground)),
        }
    }
}
