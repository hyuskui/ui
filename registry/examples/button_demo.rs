use gpui::{div, prelude::*, App, Window};

use crate::ui::button::{Button, ButtonVariant};

pub fn button_demo(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .child(Button::new("save", "Save changes").on_click(|_, _, _| println!("saved")))
        .child(Button::new("secondary", "Secondary").variant(ButtonVariant::Secondary))
        .child(Button::new("outline", "Outline").variant(ButtonVariant::Outline))
        .child(Button::new("ghost", "Ghost").variant(ButtonVariant::Ghost))
        .child(Button::new("delete", "Delete").variant(ButtonVariant::Destructive))
}
