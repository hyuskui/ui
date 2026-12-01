//! With Keyboard Shortcut
//!
//! `shortcut` adds a key cap after the text, so the tooltip also teaches the shortcut.
//! @order 2
//! @height 288

use gpui::{prelude::*, App, Window};

use crate::icons::{icon, SAVE};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::tooltip::Tooltip;

pub fn tooltip_keyboard_shortcut(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let foreground = cx.theme().foreground;

    Tooltip::new("tooltip-shortcut-save", "Save Changes").shortcut("S").trigger(
        Button::new("tooltip-shortcut-save-trigger", "")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .icon_only()
            .leading(icon(SAVE).text_color(foreground)),
    )
}
