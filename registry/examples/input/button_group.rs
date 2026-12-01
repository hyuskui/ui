//! Button Group
//!
//! Join an input and a button with `ButtonGroup`: the inner corners square off and they share
//! a border.
//! @order 12

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::field::Field;
use crate::ui::input::TextInput;

pub fn input_button_group(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let search = window.use_keyed_state("input-button-group", cx, |_, cx| {
        TextInput::new(cx).placeholder("Type to search...").bare()
    });

    div().w(px(320.)).child(
        Field::new()
            .label("Search")
            .child(ButtonGroup::new("input-button-group-actions").input(search).child(GroupButton::new("Search"))),
    )
}
