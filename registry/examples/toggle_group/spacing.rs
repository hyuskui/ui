//! Spacing
//!
//! `spacing` sets the gap between items, 8px by default, each with its own rounded border. `spacing(px(0.))` joins them into one segmented control.
//! @order 3

use gpui::{prelude::*, px, Context, Window};

use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

pub struct ToggleGroupSpacing {
    selected: Vec<usize>,
}

// "Top" starts selected, so `Default` is written out instead of derived.
impl Default for ToggleGroupSpacing {
    fn default() -> Self {
        Self { selected: vec![0] }
    }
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
