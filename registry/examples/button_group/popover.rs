//! Popover
//!
//! `wrap` makes the chevron the trigger of a `Popover` with a form for the main action.
//! @order 10

use gpui::{div, prelude::*, px, svg, Context, Entity, FontWeight, Hsla, Svg, Window};

use crate::icons::{BOT, CHEVRON_DOWN};
use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::input::TextInput;
use crate::ui::popover::{Align, Popover};
use crate::ui::textarea::Textarea;

#[derive(Default)]
pub struct ButtonGroupPopover {
    open: bool,
    task: Option<Entity<TextInput>>,
}

impl Render for ButtonGroupPopover {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let task = self
            .task
            .get_or_insert_with(|| cx.new(|cx| Textarea::new(cx).multi_line(3).placeholder("I need to...")))
            .clone();
        let theme = cx.theme();
        let (fg, muted) = (theme.foreground, theme.muted_foreground);
        let open = self.open;
        let on_open = cx.listener(|this, open: &bool, _, cx| {
            this.open = *open;
            cx.notify();
        });
        let chevron = GroupButton::new("").icon_only().leading(icon(CHEVRON_DOWN, fg)).wrap(move |button| {
            Popover::new("copilot", open)
                .align(Align::End)
                .width(px(288.0))
                .trigger(button)
                .on_open_change(on_open)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .text_sm()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(div().font_weight(FontWeight::MEDIUM).child("Start a new task with Copilot"))
                                .child(div().text_color(muted).child("Describe your task in natural language.")),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(task)
                                .child(div().text_color(muted).child("Copilot will open a pull request for review.")),
                        ),
                )
                .into_any_element()
        });
        ButtonGroup::new("copilot-actions").child(GroupButton::new("Copilot").leading(icon(BOT, fg))).child(chevron)
    }
}

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg().data(data).flex_none().size(px(16.0)).text_color(color)
}
