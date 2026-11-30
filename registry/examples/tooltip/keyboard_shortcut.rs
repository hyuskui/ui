//! With Keyboard Shortcut
//!
//! `shortcut` adds a key cap after the text, so the tooltip also teaches the shortcut.
//! @order 2

use gpui::{div, prelude::*};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::tooltip::Tooltip;

pub fn tooltip_keyboard_shortcut() -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .child(
            Tooltip::new("tooltip-shortcut-save", "Save Changes")
                .shortcut("⌘S")
                .trigger(Button::new("tooltip-shortcut-save-trigger", "Save").variant(ButtonVariant::Outline)),
        )
        .child(
            Tooltip::new("tooltip-shortcut-search", "Search")
                .shortcut("⌘K")
                .trigger(Button::new("tooltip-shortcut-search-trigger", "Search").variant(ButtonVariant::Outline)),
        )
}
