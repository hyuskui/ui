use gpui::{div, prelude::*, px, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::drawer::Drawer;

const BASE_GOAL: i32 = 350;
const STEP: i32 = 10;

#[derive(Default)]
pub struct GoalView {
    open: bool,
    /// Change from the default goal, so `Default` starts at `BASE_GOAL`.
    adjustment: i32,
}

impl Render for GoalView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let goal = BASE_GOAL + self.adjustment;

        Drawer::new("goal", self.open)
            .trigger(Button::new("goal-trigger", "Open drawer").variant(ButtonVariant::Outline))
            .title("Move goal")
            .description("Set your daily activity goal.")
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_6()
                    .child(
                        Button::new("goal-less", "−")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(goal <= 200)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.adjustment -= STEP;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(48.0))
                                    .font_weight(FontWeight::BOLD)
                                    .line_height(px(52.0))
                                    .child(goal.to_string()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child("CALORIES/DAY"),
                            ),
                    )
                    .child(
                        Button::new("goal-more", "+")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(goal >= 500)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.adjustment += STEP;
                                cx.notify();
                            })),
                    ),
            )
            .footer(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("goal-cancel", "Cancel")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })),
                    )
                    .child(Button::new("goal-submit", "Submit").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.open = false;
                            cx.notify();
                        },
                    ))),
            )
    }
}
