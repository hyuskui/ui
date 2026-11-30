use gpui::{div, prelude::*, App, Window};

use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::button_group::{ButtonGroup, GroupButton};

pub fn button_group_demo(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .child(
            ButtonGroup::new("message-actions")
                .child(GroupButton::new("Archive").on_click(|_, _, _| println!("archived")))
                .child(GroupButton::new("Report"))
                .child(GroupButton::new("Snooze")),
        )
        .child(
            ButtonGroup::new("range")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .child(GroupButton::new("Day"))
                .child(GroupButton::new("Week"))
                .child(GroupButton::new("Month"))
                .child(GroupButton::new("Year").disabled(true)),
        )
}
