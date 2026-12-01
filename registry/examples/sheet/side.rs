//! Side
//!
//! Use `side` to set the edge the sheet slides in from: `Top`, `Right` (the default), `Bottom`
//! or `Left`.
//! @order 1
//! @height 288

use gpui::{div, prelude::*, px, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::sheet::{Sheet, SheetSide};

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor \
    incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco \
    laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit \
    esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa \
    qui officia deserunt mollit anim id est laborum.";

#[derive(Default)]
pub struct SheetSideExample {
    /// The side the sheet is open on, or `None` when closed.
    open_on: Option<SheetSide>,
}

impl Render for SheetSideExample {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sides = [
            ("Top", SheetSide::Top),
            ("Right", SheetSide::Right),
            ("Bottom", SheetSide::Bottom),
            ("Left", SheetSide::Left),
        ];
        let close = |this: &mut Self, _: &gpui::ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
            this.open_on = None;
            cx.notify();
        };

        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(sides.into_iter().map(|(label, side)| {
                Button::new(("sheet-side", side as usize), label)
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_on = Some(side);
                        cx.notify();
                    }))
            }))
            .child(
                Sheet::new("sheet-side", self.open_on.is_some())
                    .side(self.open_on.unwrap_or_default())
                    // Top and bottom sheets stop at half the window; the text scrolls.
                    .max_height(window.viewport_size().height * 0.5)
                    .title("Edit profile")
                    .description("Make changes to your profile here. Click save when you're done.")
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        if !open {
                            this.open_on = None;
                        }
                        cx.notify();
                    }))
                    .children((0..10).map(|_| div().mb_2().text_sm().line_height(px(22.75)).child(LOREM)))
                    .footer(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(Button::new("sheet-side-save", "Save changes").on_click(cx.listener(close)))
                            .child(
                                Button::new("sheet-side-cancel", "Cancel")
                                    .variant(ButtonVariant::Outline)
                                    .on_click(cx.listener(close)),
                            ),
                    ),
            )
    }
}
