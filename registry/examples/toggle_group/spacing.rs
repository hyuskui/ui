//! Spacing
//!
//! `spacing` separates the items, and each one gets its own rounded border.
//! @order 3

use gpui::{prelude::*, px, Context, Window};

use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

#[derive(Default)]
pub struct ToggleGroupSpacing {
    selected: Vec<usize>,
}

impl Render for ToggleGroupSpacing {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ToggleGroup::new("toggle-group-spacing", ToggleGroupMode::Single)
            .variant(ToggleVariant::Outline)
            .size(ToggleSize::Sm)
            .spacing(px(8.0))
            .selected(self.selected.clone())
            .item("Top")
            .item("Bottom")
            .item("Left")
            .item("Right")
            .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                this.selected = selected.clone();
                cx.notify();
            }))
    }
}
