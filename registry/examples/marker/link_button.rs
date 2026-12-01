//! Links and Buttons
//!
//! With `on_click` the label brightens on hover; `link` also underlines it.
//! @order 7
//! @height 248

use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::marker::Marker;
use crate::icons::{GIT_BRANCH, ROTATE_CCW, icon};

pub fn marker_link_button(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let icon = |data: &'static [u8]| icon(data).text_color(muted);

    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(32.0))
        .py_12()
        .child(Marker::new("pull-request").icon(icon(GIT_BRANCH)).link(true).on_click(|_, _, _| {}).label("View the pull request"))
        .child(Marker::new("revert").icon(icon(ROTATE_CCW)).on_click(|_, _, _| {}).label("Revert this change"))
}
