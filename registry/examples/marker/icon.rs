//! With Icon
//!
//! An icon goes before the label, between the lines of a separator, or above the label with `column`.
//! @order 6
//! @height 356

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::marker::{Marker, MarkerVariant};
use crate::icons::{BOOK_OPEN_CHECK, GIT_BRANCH, SEARCH, icon};

pub fn marker_icon(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let icon = |data: &'static [u8]| icon(data).text_color(muted);

    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(48.0))
        .py_12()
        .child(Marker::new("branch").icon(icon(GIT_BRANCH)).label("Switched to a new branch"))
        .child(Marker::new("explored").variant(MarkerVariant::Separator).icon(icon(SEARCH)).label("Explored 4 files"))
        .child(Marker::new("synced").icon(icon(BOOK_OPEN_CHECK)).column(true).label("Syncing completed"))
}
