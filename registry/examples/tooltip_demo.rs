use gpui::prelude::*;

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::tooltip::Tooltip;

pub fn tooltip_demo() -> impl IntoElement {
    Tooltip::new("library-tip", "Add to library")
        .trigger(Button::new("library", "Hover").variant(ButtonVariant::Outline))
}
