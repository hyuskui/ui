use gpui::{div, prelude::*, px, svg, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::marker::{Marker, MarkerVariant};
use crate::ui::spinner::{Spinner, SpinnerSize};

// Lucide icons, tinted with the marker's muted text color.
const CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;
const GIT_PR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M13 6h3a2 2 0 0 1 2 2v7"/><line x1="6" x2="6" y1="9" y2="21"/></svg>"#;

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
                .icon(icon(GIT_PR))
                .on_click(|_, _, _| {})
                .child("View the pull request"),
        )
}
