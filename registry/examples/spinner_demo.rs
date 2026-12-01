use gpui::{div, prelude::*, px};

use crate::ui::item::{Item, ItemVariant};
use crate::ui::spinner::Spinner;

pub fn spinner_demo() -> impl IntoElement {
    div().w(px(320.0)).flex().flex_col().gap_4().child(
        Item::new("Processing payment...")
            .variant(ItemVariant::Muted)
            // shadcn sets `--radius: 1rem` on the demo, which makes the item's rounded-lg 16px.
            .radius(px(16.0))
            .media(Spinner::new())
            .actions(div().text_sm().child("$100.00")),
    )
}
