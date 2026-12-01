//! Portrait
//!
//! `AspectRatio::new(9.0 / 16.0)` frames tall content such as phone screenshots and stories.
//! @order 2

use gpui::{div, linear_color_stop, linear_gradient, prelude::*, px, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::aspect_ratio::AspectRatio;

pub fn aspect_ratio_portrait(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    // shadcn shows avatar.vercel.sh/shadcn1, a yellow-to-cyan diagonal, through `grayscale`
    // (and `brightness-20` in dark mode). That host sends no CORS headers, so the preview can't
    // load it; these are the grays it renders as.
    let (from, to) = if theme.background.l < 0.5 { (0x2b2b2b, 0x272727) } else { (0xd6d6d6, 0xc4c4c4) };
    div().w(px(160.0)).child(
        AspectRatio::new(9.0 / 16.0).child(
            div()
                .size_full()
                .rounded(theme.radius_lg())
                .bg(theme.muted)
                .child(div().size_full().rounded(theme.radius_lg()).bg(linear_gradient(
                    135.0,
                    linear_color_stop(rgb(from), 0.0),
                    linear_color_stop(rgb(to), 1.0),
                ))),
        ),
    )
}
