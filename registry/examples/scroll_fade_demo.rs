use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::scroll_fade::ScrollFade;

pub fn scroll_fade_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let border = theme.border;

    // `w-full max-w-xs rounded-2xl border`, scrolling twelve rows.
    ScrollFade::new("scroll-fade-demo")
        .w(px(320.0))
        .h(px(256.0))
        .rounded(px(16.0))
        .border_1()
        .border_color(border)
        .child(div().flex().flex_col().text_sm().children((1..=12).map(|n| {
            div()
                .px_4()
                .py_3()
                .when(n < 12, |this| this.border_b_1().border_color(border))
                .child(format!("Item {n}"))
        })))
}
