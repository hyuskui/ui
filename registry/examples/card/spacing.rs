//! Spacing
//!
//! `spacing` sets the gap between sections and the inset of their content to any value,
//! shadcn's `--card-spacing`.
//! @order 2

use gpui::{div, prelude::*, px, Context, Window};

use crate::examples::card_demo::login_card;
use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

const SPACINGS: [f32; 4] = [16.0, 20.0, 24.0, 32.0];

#[derive(Default)]
pub struct CardSpacing {
    selected: usize,
}

impl Render for CardSpacing {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let spacing = px(SPACINGS[self.selected]);
        let group = SPACINGS.iter().fold(
            ToggleGroup::new("card-spacing-options", ToggleGroupMode::Single)
                .variant(ToggleVariant::Outline)
                .size(ToggleSize::Sm)
                .selected([self.selected]),
            |group, value| group.item(format!("{value}px")),
        );
        div()
            .w(px(384.0))
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div().flex().justify_center().child(group.on_change(cx.listener(
                    |this, selected: &Vec<usize>, _, cx| {
                        // Single mode can clear the selection; keep the last value like shadcn.
                        if let Some(&selected) = selected.first() {
                            this.selected = selected;
                            cx.notify();
                        }
                    },
                ))),
            )
            .child(login_card("card-spacing", Some(spacing), window, cx))
    }
}
