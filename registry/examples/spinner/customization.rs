//! Customization
//!
//! `icon` swaps the default `loader-circle` for any SVG, here Lucide's `loader`. It spins and
//! takes the spinner's color like the default.
//! @order 1

use gpui::{div, prelude::*};

use crate::ui::spinner::{Spinner, SpinnerSize};

const LOADER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v4"/><path d="m16.2 7.8 2.9-2.9"/><path d="M18 12h4"/><path d="m16.2 16.2 2.9 2.9"/><path d="M12 18v4"/><path d="m4.9 19.1 2.9-2.9"/><path d="M2 12h4"/><path d="m4.9 4.9 2.9 2.9"/></svg>"#;

pub fn spinner_customization() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .child(Spinner::new().icon(LOADER))
        .child(Spinner::new().size(SpinnerSize::Lg).icon(LOADER))
}
