//! Invalid
//!
//! In an invalid `Field`, `invalid(true)` draws the destructive border and ring.
//! @order 5
//! @height 288

use gpui::{prelude::*, px, Context, SharedString, Window};

use crate::ui::field::Field;
use crate::ui::select::{Select, SelectOption};

pub struct SelectInvalid {
    value: Option<SharedString>,
    open: bool,
}

impl Default for SelectInvalid {
    fn default() -> Self {
        Self {
            value: None,
            open: false,
        }
    }
}

impl Render for SelectInvalid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Field::new()
            .label("Fruit")
            .invalid(true)
            .error("Please select a fruit.")
            .child(
                Select::new("selectinvalid", self.value.clone(), self.open)
                    .width(px(192.0))
                    .placeholder("Select a fruit")
                    .invalid(true)
                    .option(SelectOption::none("Select a fruit"))
                    .option(SelectOption::new("apple", "Apple"))
                    .option(SelectOption::new("banana", "Banana"))
                    .option(SelectOption::new("blueberry", "Blueberry"))
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.value = (!value.is_empty()).then(|| value.clone());
                        cx.notify();
                    }))
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    })),
            )
    }
}
