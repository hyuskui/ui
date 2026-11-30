//! Size
//!
//! `SpinnerSize::Sm` is 12px, `Md` (the default) 16px and `Lg` 24px.
//! @order 2

use gpui::{div, prelude::*};

use crate::ui::spinner::{Spinner, SpinnerSize};

pub fn spinner_size() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_6()
        .child(Spinner::new().size(SpinnerSize::Sm))
        .child(Spinner::new())
        .child(Spinner::new().size(SpinnerSize::Lg))
}
