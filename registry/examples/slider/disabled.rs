//! Disabled
//!
//! `disabled(true)` dims the slider and ignores pointer and keyboard input.
//! @order 5

use gpui::{div, prelude::*, px};

use crate::ui::slider::Slider;

pub fn slider_disabled() -> impl IntoElement {
    div()
        .w(px(320.0))
        .child(Slider::new("slider-disabled", 50.0).disabled(true))
}
