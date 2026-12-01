use gpui::{prelude::*, px, svg, Context, Window};

use crate::icons::{BOLD, ITALIC, UNDERLINE};
use crate::theme::ActiveTheme;
use crate::ui::toggle::ToggleVariant;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

#[derive(Default)]
pub struct EditorToolbar {
    styles: Vec<usize>,
}

impl Render for EditorToolbar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fg = cx.theme().foreground;
        let icon = |data: &'static [u8]| svg().data(data).size(px(16.0)).text_color(fg);
        ToggleGroup::new("text-style", ToggleGroupMode::Multiple)
            .variant(ToggleVariant::Outline)
            .selected(self.styles.clone())
            .item(icon(BOLD))
            .item(icon(ITALIC))
            .item(icon(UNDERLINE))
            .on_change(cx.listener(|this, styles: &Vec<usize>, _, cx| {
                this.styles = styles.clone();
                cx.notify();
            }))
    }
}
