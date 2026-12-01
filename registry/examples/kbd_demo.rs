use gpui::{div, prelude::*};

use crate::ui::kbd::{Kbd, KbdGroup};

pub fn kbd_demo() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .child(
            KbdGroup::new()
                .child(Kbd::new("⌘"))
                .child(Kbd::new("⇧"))
                .child(Kbd::new("⌥"))
                .child(Kbd::new("⌃")),
        )
        .child(KbdGroup::new().child(Kbd::new("Ctrl")).child("+").child(Kbd::new("B")))
}
