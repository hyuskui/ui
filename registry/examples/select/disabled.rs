//! Disabled
//!
//! `disabled(true)` dims the trigger and keeps the list closed; an option can be disabled too.
//! @order 4
//! @height 288

use gpui::{prelude::*, px, Context, SharedString, Window};

use crate::ui::select::{Select, SelectOption};

pub struct SelectDisabled {
    value: Option<SharedString>,
    open: bool,
}

impl Default for SelectDisabled {
    fn default() -> Self {
        Self {
            value: None,
            open: false,
        }
    }
}

impl Render for SelectDisabled {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Select::new("selectdisabled", self.value.clone(), self.open)
            .width(px(192.0))
            .placeholder("Select a fruit")
            .disabled(true)
            .option(SelectOption::none("Select a fruit"))
            .option(SelectOption::new("apple", "Apple"))
            .option(SelectOption::new("banana", "Banana"))
            .option(SelectOption::new("blueberry", "Blueberry"))
            .option(SelectOption::new("grapes", "Grapes").disabled(true))
            .option(SelectOption::new("pineapple", "Pineapple"))
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.value = (!value.is_empty()).then(|| value.clone());
                cx.notify();
            }))
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
    }
}
