//! Outline
//!
//! `ToggleVariant::Outline` draws one border around the group, with a divider between items.
//! @order 1

use gpui::{prelude::*, Context, Window};

use crate::ui::toggle::ToggleVariant;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

pub struct ToggleGroupOutline {
    selected: Vec<usize>,
}

// "All" starts selected, so `Default` is written out instead of derived.
impl Default for ToggleGroupOutline {
    fn default() -> Self {
        Self { selected: vec![0] }
    }
}

impl Render for ToggleGroupOutline {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ToggleGroup::new("toggle-group-outline", ToggleGroupMode::Single)
            .variant(ToggleVariant::Outline)
            .selected(self.selected.clone())
            .item("All")
            .item("Missed")
            .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                this.selected = selected.clone();
                cx.notify();
            }))
    }
}
