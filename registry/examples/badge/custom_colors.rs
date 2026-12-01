//! Custom Colors
//!
//! `Badge` is `Styled`, so `.bg()` and `.text_color()` replace the variant's colors.
//! @order 5

use gpui::{div, prelude::*, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::badge::Badge;

pub fn badge_custom_colors(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let dark = cx.theme().background.l < 0.5;
    // Tailwind's 50 and 700 shades, or 950 and 300 in dark mode, as in shadcn's example.
    let colors: [(&str, u32, u32, u32, u32); 5] = [
        ("Blue", 0xeff6ff, 0x1447e6, 0x162456, 0x8ec5ff),
        ("Green", 0xf0fdf4, 0x008236, 0x032e15, 0x7bf1a8),
        ("Sky", 0xf0f9ff, 0x0069a8, 0x052f4a, 0x74d4ff),
        ("Purple", 0xfaf5ff, 0x8200db, 0x3c0366, 0xdab2ff),
        ("Red", 0xfef2f2, 0xc10007, 0x460809, 0xffa2a2),
    ];
    div().flex().flex_wrap().gap_2().children(colors.into_iter().map(|(label, bg, fg, dark_bg, dark_fg)| {
        let (bg, fg) = if dark { (dark_bg, dark_fg) } else { (bg, fg) };
        Badge::new(label).bg(rgb(bg)).text_color(rgb(fg))
    }))
}
