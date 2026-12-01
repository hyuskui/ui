//! Align Item With Trigger
//!
//! By default the list opens over the trigger with the chosen item on it. `align_item_with_trigger(false)`
//! opens it below instead.
//! @order 1
//! @height 288

use gpui::{prelude::*, px, Context, SharedString, Window};

use crate::ui::field::Field;
use crate::ui::select::{Select, SelectOption};
use crate::ui::switch::Switch;

pub struct SelectAlignItem {
    value: Option<SharedString>,
    open: bool,
    align: bool,
}

impl Default for SelectAlignItem {
    fn default() -> Self {
        Self {
            value: Some("banana".into()),
            open: false,
            align: true,
        }
    }
}

impl Render for SelectAlignItem {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
            .w(px(320.0))
            .flex()
            .flex_col()
            .gap_5()
            .child(
                Field::new()
                    .horizontal(true)
                    .label("Align Item")
                    .description("Toggle to align the item with the trigger.")
                    .child(
                        Switch::new("align-item", self.align).on_toggle(cx.listener(|this, on: &bool, _, cx| {
                            this.align = *on;
                            cx.notify();
                        })),
                    ),
            )
            .child(
                Select::new("selectalignitem", self.value.clone(), self.open)
                    .width(px(320.0))
                    .placeholder("Select a fruit")
                    .align_item_with_trigger(self.align)
                    .option(SelectOption::none("Select a fruit"))
                    .option(SelectOption::new("apple", "Apple"))
                    .option(SelectOption::new("banana", "Banana"))
                    .option(SelectOption::new("blueberry", "Blueberry"))
                    .option(SelectOption::new("grapes", "Grapes"))
                    .option(SelectOption::new("pineapple", "Pineapple"))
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
