//! Select
//!
//! A `Select` in a field, with a label and help text.
//! @order 3

use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ui::field::Field;
use crate::ui::select::{Select, SelectOption};

const DEPARTMENTS: [(&str, &str); 8] = [
    ("engineering", "Engineering"),
    ("design", "Design"),
    ("marketing", "Marketing"),
    ("sales", "Sales"),
    ("support", "Customer Support"),
    ("hr", "Human Resources"),
    ("finance", "Finance"),
    ("operations", "Operations"),
];

#[derive(Default)]
pub struct FieldSelect {
    department: Option<SharedString>,
    open: bool,
}

impl Render for FieldSelect {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let select = DEPARTMENTS
            .iter()
            .fold(
                Select::new("field-select-department", self.department.clone(), self.open)
                    .placeholder("Choose department")
                    .width(px(320.)),
                |select, (value, label)| select.option(SelectOption::new(*value, *label)),
            )
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            }))
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.department = Some(value.clone());
                cx.notify();
            }));

        div().w(px(320.)).child(
            Field::new()
                .label("Department")
                .description("Select your department or area of work.")
                .child(select),
        )
    }
}
