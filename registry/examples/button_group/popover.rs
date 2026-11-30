//! Popover
//!
//! A group whose chevron opens a `Popover` with more options for the main action.
//! @order 7

use gpui::{div, prelude::*, px, svg, Context, FontWeight, Hsla, Svg, Window};

use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::popover::{Align, Popover};
use crate::icons::{BOT, CHEVRON_DOWN};

#[derive(Default)]
pub struct ButtonGroupPopover {
    open: bool,
}

impl Render for ButtonGroupPopover {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, muted) = (theme.foreground, theme.muted_foreground);
        div().h(px(200.0)).child(
            Popover::new("copilot", self.open)
                .align(Align::End)
                .width(px(260.0))
                .trigger(
                    ButtonGroup::new("copilot-actions")
                        .child(
                            GroupButton::new("Copilot")
                                .leading(icon(BOT, fg))
                                .on_click(|_, _, cx| cx.stop_propagation()),
                        )
                        .child(GroupButton::new("").icon_only().leading(icon(CHEVRON_DOWN, fg))),
                )
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .child(div().font_weight(FontWeight::MEDIUM).child("Start a new task with Copilot"))
                .child(
                    div()
                        .mt_1()
                        .text_color(muted)
                        .child("Describe your task in natural language and Copilot will open a pull request."),
                ),
        )
    }
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
