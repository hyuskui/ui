//! Border
//!
//! `MarkerVariant::Border` draws a line under each row.
//! @order 5
//! @height 287

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::marker::{Marker, MarkerVariant};
use crate::icons::{FILE_TEXT, GIT_BRANCH, SEARCH, icon};

pub fn marker_border(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let icon = |data: &'static [u8]| icon(data).text_color(muted);

    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .py_12()
        .child(Marker::new("branch").variant(MarkerVariant::Border).icon(icon(GIT_BRANCH)).label("Switched to release-candidate"))
        .child(Marker::new("reviewed").variant(MarkerVariant::Border).icon(icon(SEARCH)).label("Reviewed 8 related files"))
        .child(Marker::new("notes").variant(MarkerVariant::Border).icon(icon(FILE_TEXT)).label("Opened implementation notes"))
}
