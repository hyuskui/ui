//! Switch
//!
//! `form.on_change(...)` hands a switch's or checkbox's new value straight to a `bool` field;
//! `boolean().accepted(...)` requires it on.
//! @order 6
//! @height 360

use gpui::{div, prelude::*, px, App, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::form::{boolean, debug_json, field, Form, FormExt, Schema};
use crate::ui::switch::Switch;
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Default, Debug, PartialEq)]
struct Security {
    two_factor: bool,
}

fn security_schema() -> Schema<Security> {
    Schema::<Security>::new().field(
        field!(two_factor),
        boolean().accepted("It is highly recommended to enable two-factor authentication."),
    )
}

pub fn form_switch(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-switch", cx, |_, _| {
        Form::new(Security::default()).schema(security_schema()).on_success(|values, _, cx| {
            toast(
                Toast::new("You submitted the following values:").code(debug_json(values)),
                cx,
            )
        })
    });
    let focus = form.focus_handle(&field!(two_factor), window, cx);
    let f = form.read(cx);

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Security Settings")
                .description("Manage your account security preferences.")
                .child(
                    f.field("two_factor")
                        .horizontal(true)
                        .label("Multi-factor authentication")
                        .description("Enable multi-factor authentication to secure your account.")
                        .child(
                            Switch::new("form-switch-two-factor", f.values().two_factor)
                                .focus_handle(focus)
                                .invalid(f.invalid("two_factor"))
                                .on_toggle(form.on_change(field!(two_factor))),
                        ),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-switch-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-switch-save", "Save").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
