//! h1
//!
//! `Typography::h1` is the page title: extra bold at 36px.
//! @order 1

use gpui::{div, prelude::*, px};

use crate::ui::typography::Typography;

pub fn typography_h1() -> impl IntoElement {
    div().w(px(560.0)).child(Typography::h1("Taxing Laughter: The Joke Tax Chronicles"))
}
