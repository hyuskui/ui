//! Vertical
//!
//! `ToggleGroupOrientation::Vertical` stacks the items in a column.
//! @order 4

use gpui::{prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::ToggleVariant;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode, ToggleGroupOrientation};
use crate::icons::{BOLD, ITALIC, UNDERLINE};

pub struct ToggleGroupVertical {
    selected: Vec<usize>,
}

// Bold and italic start pressed, so `Default` is written out instead of derived.
impl Default for ToggleGroupVertical {
    fn default() -> Self {
        Self { selected: vec![0, 1] }
    }
}

impl Render for ToggleGroupVertical {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        let icon = |data: &'static [u8]| svg().data(data).size(px(16.0)).text_color(fg);
        ToggleGroup::new("toggle-group-vertical", ToggleGroupMode::Multiple)
            .variant(ToggleVariant::Outline)
            .orientation(ToggleGroupOrientation::Vertical)
            .selected(self.selected.clone())
            .item(icon(BOLD))
            .item(icon(ITALIC))
            .item(icon(UNDERLINE))
            .on_change(cx.listener(|this, selected: &Vec<usize>, _, cx| {
                this.selected = selected.clone();
                cx.notify();
            }))
    }
}
