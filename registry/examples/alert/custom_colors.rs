//! Custom Colors
//!
//! `background`, `border_color` and `foreground` override the theme's palette, here for an amber
//! warning that reads in both light and dark mode. The description keeps its muted color.
//! @order 4

use gpui::{div, prelude::*, px, rgb, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::alert::{Alert, AlertIcon};

pub fn alert_custom_colors(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Tailwind's amber-50 / 200 / 900 on a light theme, amber-950 / 900 / 50 on a dark one.
    let dark = cx.theme().background.l < 0.5;
    let (background, border, foreground) = if dark {
        (rgb(0x461901), rgb(0x7b3306), rgb(0xfffbeb))
    } else {
        (rgb(0xfffbeb), rgb(0xfee685), rgb(0x7b3306))
    };

    div().w(px(448.0)).child(
        Alert::new("Your subscription will expire in 3 days.")
            .description(
                "Renew now to avoid service interruption or upgrade to a paid plan to continue using the service.",
            )
            .icon(AlertIcon::TriangleAlert)
            .background(background)
            .border_color(border)
            .foreground(foreground),
    )
}
