//! Size
//!
//! `SpinnerSize::Sm` is 12px, `Md` (the default) 16px and `Lg` 24px. Pass pixels for anything
//! else, such as `px(32.0)`.
//! @order 2

use gpui::{div, prelude::*, px};

use crate::ui::spinner::{Spinner, SpinnerSize};

pub fn spinner_size() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_6()
        .child(Spinner::new().size(SpinnerSize::Sm))
        .child(Spinner::new())
        .child(Spinner::new().size(SpinnerSize::Lg))
        .child(Spinner::new().size(px(32.0)))
}
