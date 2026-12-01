//! Size
//!
//! `size` takes the same `ToggleSize` values as a single toggle and applies them to every item.
//! @order 2

use gpui::{div, prelude::*, Context, Window};

use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

pub struct ToggleGroupSizes {
    small: Vec<usize>,
    default: Vec<usize>,
}

// "Top" starts selected in both, so `Default` is written out instead of derived.
impl Default for ToggleGroupSizes {
    fn default() -> Self {
        Self { small: vec![0], default: vec![0] }
    }
}

impl Render for ToggleGroupSizes {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_4()
            .child(
                ToggleGroup::new("toggle-group-sm", ToggleGroupMode::Single)
                    .variant(ToggleVariant::Outline)
                    .size(ToggleSize::Sm)
                    .selected(self.small.clone())
                    .item("Top")
                    .item("Bottom")
                    .item("Left")
                    .item("Right")
                    .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                        this.small = selected.clone();
                        cx.notify();
                    })),
            )
            .child(
                ToggleGroup::new("toggle-group-default", ToggleGroupMode::Single)
                    .variant(ToggleVariant::Outline)
                    .selected(self.default.clone())
                    .item("Top")
                    .item("Bottom")
                    .item("Left")
                    .item("Right")
                    .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                        this.default = selected.clone();
                        cx.notify();
                    })),
            )
    }
}
