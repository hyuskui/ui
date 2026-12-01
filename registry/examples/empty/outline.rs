//! Outline
//!
//! `outline(true)` draws a dashed border around the area, the usual look for a drop zone.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::icons::TABLER_CLOUD;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::empty::Empty;

pub fn empty_outline() -> impl IntoElement {
    div().w(px(558.0)).child(
        Empty::new("Cloud Storage Empty")
            .description("Upload files to your cloud storage to access them anywhere.")
            .icon(TABLER_CLOUD)
            .outline(true)
            .child(
                Button::new("empty-outline-upload", "Upload Files")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm),
            ),
    )
}
