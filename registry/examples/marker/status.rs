//! Status
//!
//! Put a `Spinner` in the icon slot while work is in progress.
//! @order 2
//! @height 248

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::marker::{Marker, MarkerVariant};
use crate::ui::spinner::Spinner;

pub fn marker_status(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;

    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(32.0))
        .py_12()
        .child(Marker::new("compacting").icon(Spinner::new().color(muted)).label("Compacting conversation"))
        .child(Marker::new("tests").variant(MarkerVariant::Separator).icon(Spinner::new().color(muted)).label("Running tests"))
}
