use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::aspect_ratio::AspectRatio;

pub fn aspect_ratio_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    div().w(px(400.0)).child(
        AspectRatio::new(16.0 / 9.0).child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_1()
                .rounded(theme.radius)
                .bg(theme.muted)
                .text_color(theme.muted_foreground)
                .child(div().text_2xl().text_color(theme.foreground).child("16 : 9"))
                .child(div().text_sm().child("Resize the parent; the height follows.")),
        ),
    )
}
