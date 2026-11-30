use gpui::{div, prelude::*, px, App, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::spinner::{Spinner, SpinnerSize};

pub fn spinner_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_6()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .w(px(320.0))
                .px_4()
                .py_3()
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .bg(theme.muted.opacity(0.5))
                .text_sm()
                .child(Spinner::new())
                .child(div().flex_1().font_weight(FontWeight::MEDIUM).child("Processing payment"))
                .child(div().text_color(theme.muted_foreground).child("$100.00")),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_6()
                .child(Spinner::new().size(SpinnerSize::Sm))
                .child(Spinner::new())
                .child(Spinner::new().size(SpinnerSize::Lg))
                .child(Spinner::new().size(SpinnerSize::Lg).color(theme.muted_foreground)),
        )
}
