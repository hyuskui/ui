use gpui::{div, prelude::*};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::popover::Side;
use crate::ui::tooltip::Tooltip;

pub fn tooltip_demo() -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .child(
            Tooltip::new("library-tip", "Add to library")
                .trigger(Button::new("library", "Hover").variant(ButtonVariant::Outline)),
        )
        .child(
            Tooltip::new("share-tip", "Copy a share link")
                .side(Side::Bottom)
                .trigger(Button::new("share", "Below").variant(ButtonVariant::Outline)),
        )
}
