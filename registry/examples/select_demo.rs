use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ui::select::{Select, SelectOption};

#[derive(Default)]
pub struct FruitSelect {
    fruit: Option<SharedString>,
    open: bool,
}

impl Render for FruitSelect {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Top-aligned so the list has room to open downward in the preview.
        div().h(px(310.0)).child(
            Select::new("fruit", self.fruit.clone(), self.open)
                .placeholder("Select a fruit")
                .label("Fruits")
                .option(SelectOption::new("apple", "Apple"))
                .option(SelectOption::new("banana", "Banana"))
                .option(SelectOption::new("blueberry", "Blueberry"))
                .option(SelectOption::new("grapes", "Grapes"))
                .separator()
                .label("Vegetables")
                .option(SelectOption::new("carrot", "Carrot"))
                .option(SelectOption::new("potato", "Potato").disabled(true))
                .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                    this.fruit = Some(value.clone());
                    cx.notify();
                }))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                })),
        )
    }
}
