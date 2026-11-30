//! Customization
//!
//! `icon` swaps the default `loader-circle` for any SVG, here Lucide's `loader`. It spins and
//! takes the spinner's color like the default.
//! @order 1

use gpui::{div, prelude::*};

use crate::ui::spinner::{Spinner, SpinnerSize};
use crate::icons::LOADER;

pub fn spinner_customization() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(Spinner::new().icon(LOADER))
        .child(Spinner::new().size(SpinnerSize::Lg).icon(LOADER))
}
