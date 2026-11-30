use gpui::{div, prelude::*, Context, FontWeight, Window};

use crate::ui::toggle::ToggleVariant;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

#[derive(Default)]
pub struct EditorToolbar {
    styles: Vec<usize>,
    align: Vec<usize>,
}

impl Render for EditorToolbar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_4()
            .child(
                ToggleGroup::new("text-style", ToggleGroupMode::Multiple)
                    .variant(ToggleVariant::Outline)
                    .selected(self.styles.clone())
                    .item(div().font_weight(FontWeight::BOLD).child("B"))
                    .item(div().underline().child("U"))
                    .item(div().line_through().child("S"))
                    .on_change(cx.listener(|this, styles: &Vec<usize>, _, cx| {
                        this.styles = styles.clone();
                        cx.notify();
                    })),
            )
            .child(
                ToggleGroup::new("text-align", ToggleGroupMode::Single)
                    .selected(self.align.clone())
                    .item("Left")
                    .item("Center")
                    .item("Right")
                    .on_change(cx.listener(|this, align: &Vec<usize>, _, cx| {
                        this.align = align.clone();
                        cx.notify();
                    })),
            )
    }
}
