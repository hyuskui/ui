//! Align
//!
//! `align` lines the content up with the trigger's start, center (the default) or end.
//! @order 2
//! @height 288

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::popover::{Align, Popover};

#[derive(Default)]
pub struct PopoverAlign {
    /// Index of the open popover, if any.
    open: Option<usize>,
}

impl Render for PopoverAlign {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let aligns = [("Start", Align::Start), ("Center", Align::Center), ("End", Align::End)];

        div()
            .flex()
            .gap_6()
            .children(aligns.into_iter().enumerate().map(|(ix, (label, align))| {
                Popover::new(("popover-align", ix), self.open == Some(ix))
                    .align(align)
                    .width(px(160.0))
                    .trigger(
                        Button::new(("popover-align-trigger", ix), label)
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm),
                    )
                    .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                        this.open = open.then_some(ix);
                        cx.notify();
                    }))
                    .child(format!("Aligned to {}", label.to_lowercase()))
            }))
    }
}
