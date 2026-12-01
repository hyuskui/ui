//! Responsive Layout
//!
//! `horizontal(true)` puts the label and help text beside the control, the layout shadcn's
//! `orientation="responsive"` switches to when the form is wide enough.
//! @order 11

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::field::{Field, FieldSet};
use crate::ui::input::TextInput;

pub fn field_responsive(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let name = window.use_keyed_state("field-responsive-name", cx, |_, cx| TextInput::new(cx).placeholder("Evil Rabbit"));

    div().w(px(512.)).child(
        FieldSet::new()
            .legend("Profile")
            .description("Fill in your profile information.")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .child(
                        Field::new()
                            .horizontal(true)
                            .label("Name")
                            .description("Provide your full name for identification")
                            .child(div().w(px(192.)).child(name)),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(Button::new("field-responsive-submit", "Submit"))
                            .child(Button::new("field-responsive-cancel", "Cancel").variant(ButtonVariant::Outline)),
                    ),
            ),
    )
}
