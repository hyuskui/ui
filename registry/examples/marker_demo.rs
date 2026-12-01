use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::marker::{Marker, MarkerVariant};
use crate::ui::spinner::Spinner;
use crate::icons::{GIT_BRANCH, SEARCH, icon};

pub fn marker_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let icon = |data: &'static [u8]| icon(data).text_color(muted);

    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(32.0))
        .py_12()
        .child(Marker::new("branch").icon(icon(GIT_BRANCH)).label("Switched to a new branch"))
        .child(Marker::new("thinking").icon(Spinner::new().color(muted)).shimmer(true).label("Thinking..."))
        .child(Marker::new("compacted").variant(MarkerVariant::Separator).label("Conversation compacted"))
        .child(Marker::new("explored").icon(icon(SEARCH)).label("Explored 4 files"))
}
