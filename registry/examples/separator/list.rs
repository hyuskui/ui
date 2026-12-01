//! List
//!
//! Horizontal separators between the rows of a key and value list.
//! @order 3

use gpui::{div, prelude::*, px, AnyElement, App, Window};

use crate::theme::ActiveTheme;
use crate::ui::separator::Separator;

pub fn separator_list(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let rows = [
        ("Item 1", "Value 1"),
        ("Item 2", "Value 2"),
        ("Item 3", "Value 3"),
    ];

    let mut children: Vec<AnyElement> = Vec::new();
    for (ix, (key, value)) in rows.into_iter().enumerate() {
        if ix > 0 {
            children.push(Separator::horizontal().into_any_element());
        }
        children.push(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(key)
                .child(div().text_color(muted).child(value))
                .into_any_element(),
        );
    }

    div().w(px(384.0)).flex().flex_col().gap_2().text_sm().line_height(px(20.0)).children(children)
}
