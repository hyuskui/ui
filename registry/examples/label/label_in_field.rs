//! Label in Field
//!
//! For form fields, use the Field component, which includes a label, a description and error
//! handling. This is the Field demo.
//! @order 1
//! @height 704

use gpui::{div, prelude::*, px, Context, Entity, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::checkbox::Checkbox;
use crate::ui::field::{Field, FieldSet};
use crate::ui::input::TextInput;
use crate::ui::select::{Select, SelectOption};
use crate::ui::textarea::Textarea;

const MONTHS: [&str; 12] = ["01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12"];
const YEARS: [&str; 6] = ["2024", "2025", "2026", "2027", "2028", "2029"];

/// A checkout form: fields grouped under legends, selects in a row, a checkbox and a textarea.
#[derive(Default)]
pub struct LabelInField {
    inputs: Option<[Entity<TextInput>; 4]>,
    month: Option<SharedString>,
    year: Option<SharedString>,
    open: Option<&'static str>,
    same_as_shipping: Option<bool>,
}

impl LabelInField {
    fn select(
        &self,
        id: &'static str,
        placeholder: &'static str,
        values: &'static [&'static str],
        value: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> Select {
        values
            .iter()
            .fold(
                Select::new(id, value, self.open == Some(id)).placeholder(placeholder).width(px(138.7)),
                |select, value| select.option(SelectOption::new(*value, *value)),
            )
            .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                this.open = open.then_some(id);
                cx.notify();
            }))
            .on_change(cx.listener(move |this, value: &SharedString, _, cx| {
                if id == "field-demo-month" {
                    this.month = Some(value.clone());
                } else {
                    this.year = Some(value.clone());
                }
                cx.notify();
            }))
    }
}

impl Render for LabelInField {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [name, number, cvv, comments] = self
            .inputs
            .get_or_insert_with(|| {
                [
                    cx.new(|cx| TextInput::new(cx).placeholder("Evil Rabbit")),
                    cx.new(|cx| TextInput::new(cx).placeholder("1234 5678 9012 3456")),
                    cx.new(|cx| TextInput::new(cx).placeholder("123")),
                    cx.new(|cx| Textarea::new(cx).placeholder("Add any additional comments")),
                ]
            })
            .clone();
        let same = self.same_as_shipping.unwrap_or(true);
        let month = self.select("field-demo-month", "MM", &MONTHS, self.month.clone(), cx);
        let year = self.select("field-demo-year", "YYYY", &YEARS, self.year.clone(), cx);

        // `FieldGroup`: 20px apart. `FieldSeparator`: a hairline in a 20px row that the
        // group's gaps squeeze to 12px on each side.
        div()
            .w(px(448.))
            .flex()
            .flex_col()
            .gap_5()
            .child(
                FieldSet::new()
                    .legend("Payment Method")
                    .description("All transactions are secure and encrypted")
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_5()
                            .child(Field::new().label("Name on Card").child(name))
                            .child(
                                Field::new()
                                    .label("Card Number")
                                    .description("Enter your 16-digit card number")
                                    .child(number),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_4()
                                    .child(div().flex_1().child(Field::new().label("Month").child(month)))
                                    .child(div().flex_1().child(Field::new().label("Year").child(year)))
                                    .child(div().flex_1().child(Field::new().label("CVV").child(cvv))),
                            ),
                    ),
            )
            .child(div().my(px(-8.)).h(px(20.)).flex().items_center().child(div().w_full().h(px(1.)).bg(cx.theme().border)))
            .child(
                FieldSet::new()
                    .legend("Billing Address")
                    .description("The billing address associated with your payment method")
                    .child(
                        Checkbox::new("field-demo-same-as-shipping", same)
                            .label("Same as shipping address")
                            .label_weight(FontWeight::NORMAL)
                            .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                                this.same_as_shipping = Some(*checked);
                                cx.notify();
                            })),
                    ),
            )
            .child(Field::new().label("Comments").child(comments))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("field-demo-submit", "Submit"))
                    .child(Button::new("field-demo-cancel", "Cancel").variant(ButtonVariant::Outline)),
            )
    }
}
