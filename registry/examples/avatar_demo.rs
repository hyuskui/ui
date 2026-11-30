use gpui::{div, prelude::*, px};

use crate::ui::avatar::Avatar;

pub fn avatar_demo() -> impl IntoElement {
    div()
        .flex()
        .gap_3()
        .child(Avatar::new("HK").src("https://github.com/hyuskui.png"))
        .child(Avatar::new("ZD"))
        .child(Avatar::new("RS").size(px(40.0)))
}
