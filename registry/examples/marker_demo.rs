use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::marker::{Marker, MarkerVariant};
use crate::ui::spinner::{Spinner, SpinnerSize};
use crate::icons::{CHECK, GIT_PULL_REQUEST};

pub fn marker_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let icon = |data: &'static [u8]| svg().data(data).size(px(16.0)).text_color(muted);

    div()
        .w(px(420.0))
        .flex()
        .flex_col()
        .gap_4()
        .child(
            Marker::new("today")
                .variant(MarkerVariant::Separator)
                .child("Today"),
        )
        .child(
            Marker::new("explored")
                .variant(MarkerVariant::Border)
                .icon(icon(CHECK))
                .child("Explored 4 files"),
        )
        .child(Marker::new("note").child("You switched the model to Large."))
        .child(
            Marker::new("thinking")
                .icon(Spinner::new().size(SpinnerSize::Md).color(muted))
                .shimmer(true)
                .child("Thinking about the release notes..."),
        )
        .child(
            Marker::new("pull-request")
                .icon(icon(GIT_PULL_REQUEST))
                .on_click(|_, _, _| {})
                .child("View the pull request"),
        )
}
