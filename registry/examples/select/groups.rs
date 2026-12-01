//! Groups
//!
//! `label` starts a group and `separator` ends one.
//! @order 2
//! @height 288

use gpui::{prelude::*, px, Context, SharedString, Window};

use crate::ui::select::{Select, SelectOption};

pub struct SelectGroups {
    value: Option<SharedString>,
    open: bool,
}

impl Default for SelectGroups {
    fn default() -> Self {
        Self {
            value: None,
            open: false,
        }
    }
}

impl Render for SelectGroups {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Select::new("selectgroups", self.value.clone(), self.open)
            .width(px(192.0))
            .placeholder("Select a fruit")
            .label("Fruits")
            .option(SelectOption::new("apple", "Apple"))
            .option(SelectOption::new("banana", "Banana"))
            .option(SelectOption::new("blueberry", "Blueberry"))
            .separator()
            .label("Vegetables")
            .option(SelectOption::new("carrot", "Carrot"))
            .option(SelectOption::new("broccoli", "Broccoli"))
            .option(SelectOption::new("spinach", "Spinach"))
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
