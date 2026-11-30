//! Vertical
//!
//! `ToggleGroupOrientation::Vertical` stacks the items in a column.
//! @order 4

use gpui::{prelude::*, px, svg, Context, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::ToggleVariant;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode, ToggleGroupOrientation};

const BOLD: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8"/></svg>"#;
const ITALIC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="19" x2="10" y1="4" y2="4"/><line x1="14" x2="5" y1="20" y2="20"/><line x1="15" x2="9" y1="4" y2="20"/></svg>"#;
const UNDERLINE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4v6a6 6 0 0 0 12 0V4"/><line x1="4" x2="20" y1="20" y2="20"/></svg>"#;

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
