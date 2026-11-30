//! Custom Colors
//!
//! `Badge` is `Styled`, so `.bg()` and `.text_color()` replace the variant's colors.
//! @order 4

use gpui::{div, prelude::*, rgb, rgba};

use crate::ui::badge::Badge;

pub fn badge_custom_colors() -> impl IntoElement {
    // Tailwind's 500 shade at 10% opacity behind its 600 shade, readable in light and dark themes.
    let colors = [
        ("Blue", 0x3b82f61a, 0x2563eb),
        ("Green", 0x22c55e1a, 0x16a34a),
        ("Sky", 0x0ea5e91a, 0x0284c7),
        ("Purple", 0xa855f71a, 0x9333ea),
        ("Red", 0xef44441a, 0xdc2626),
    ];
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .children(
            colors
                .into_iter()
                .map(|(label, bg, fg)| Badge::new(label).bg(rgba(bg)).text_color(rgb(fg))),
        )
}
