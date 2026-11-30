//! Side
//!
//! `side` sets the window edge the sheet opens from: `Top`, `Right` (the default), `Bottom` or
//! `Left`.
//! @order 1

use gpui::{div, prelude::*, Context, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::field::Field;
use crate::ui::input::TextInput;
use crate::ui::sheet::{Sheet, SheetSide};

#[derive(Default)]
pub struct SheetSideExample {
    /// The side the sheet is open on, or `None` when closed.
    open_on: Option<SheetSide>,
}

impl Render for SheetSideExample {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = window.use_keyed_state("sheet-side-name", cx, |_, cx| {
            TextInput::new(cx).default_value("Pedro Duarte")
        });
        let username = window.use_keyed_state("sheet-side-username", cx, |_, cx| {
            TextInput::new(cx).default_value("@peduarte")
        });
        let sides = [
            ("Top", SheetSide::Top),
            ("Right", SheetSide::Right),
            ("Bottom", SheetSide::Bottom),
            ("Left", SheetSide::Left),
        ];

        div()
            .flex()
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
                    .title("Edit profile")
                    .description("Make changes to your profile here. Click save when you're done.")
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        if !open {
                            this.open_on = None;
                        }
                        cx.notify();
                    }))
                    .child(Field::new().label("Name").child(name))
                    .child(Field::new().label("Username").child(username))
                    .footer(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(Button::new("sheet-side-save", "Save changes").on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.open_on = None;
                                    cx.notify();
                                },
                            )))
                            .child(
                                Button::new("sheet-side-close", "Close")
                                    .variant(ButtonVariant::Outline)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_on = None;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }
}
