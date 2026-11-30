//! Array Fields
//!
//! `append`, `insert`, `swap` and `remove` edit a `Vec` field. `keys` gives each row a
//! stable key, so a row keeps its input (and focus) when others move. `each` validates every
//! item; errors land on paths like `emails.1.address` and move with their rows.
//! @order 8
//! @height 760

use gpui::{div, prelude::*, px, App, Window};

use crate::icons::{icon, ARROW_UP, X};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::field::{Field, FieldSet};
use crate::ui::form::{array, debug_json, field, string, Form, FormExt, Schema};
use crate::ui::input_group::InputGroup;
use crate::ui::toast::{toast, Toast, Toaster};

const MAX_EMAILS: usize = 5;

#[derive(Clone, Default, Debug, PartialEq)]
struct Email {
    address: String,
}

#[derive(Clone, Debug, PartialEq)]
struct ContactEmails {
    emails: Vec<Email>,
}

fn contact_schema() -> Schema<ContactEmails> {
    Schema::<ContactEmails>::new()
        .field(
            field!(emails),
            array()
                .min(1, "Add at least one email address.")
                .max(MAX_EMAILS, "You can add up to 5 email addresses."),
        )
        .each(field!(emails), field!(address), string().email("Enter a valid email address."))
}

pub fn form_array(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-array", cx, |_, _| {
        Form::new(ContactEmails {
            emails: vec![Email::default(), Email::default()],
        })
        .schema(contact_schema())
        .on_success(|values, _, cx| {
            toast(
                Toast::new("You submitted the following values:").code(debug_json(values)),
                cx,
            )
        })
    });
    let muted = cx.theme().muted_foreground;
    let keys = form.read(cx).keys(&field!(emails));
    let count = keys.len();

    let rows = keys.into_iter().enumerate().map(|(ix, key)| {
        let input = form.item_input(key, field!(emails[ix].address), window, cx, |input| {
            input.bare().placeholder("name@example.com")
        });
        let (remove, raise) = (form.downgrade(), form.downgrade());
        let group = InputGroup::new(input).when(count > 1, |group| {
            group.trailing(
                div()
                    .flex()
                    // The first row has nowhere to move up to.
                    .when(ix > 0, |this| {
                        this.child(
                            Button::new(("form-array-up", key), "")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .icon_only()
                                .leading(icon(ARROW_UP).text_color(muted))
                                .on_click(move |_, _, cx| {
                                    raise
                                        .update(cx, |form, cx| form.swap(&field!(emails), ix, ix - 1, cx))
                                        .ok();
                                }),
                        )
                    })
                    .child(
                        Button::new(("form-array-remove", key), "")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .icon_only()
                            .leading(icon(X).text_color(muted))
                            .on_click(move |_, _, cx| {
                                remove
                                    .update(cx, |form, cx| form.remove(&field!(emails), ix, cx))
                                    .ok();
                            }),
                    ),
            )
        });
        form.read(cx).field(&format!("emails.{ix}.address")).child(group)
    });
    let rows: Vec<_> = rows.collect();
    let f = form.read(cx);
    let (add, insert) = (form.downgrade(), form.downgrade());

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Contact Emails")
                .description("Manage your contact email addresses.")
                .child(
                    FieldSet::new()
                        .legend("Email Addresses")
                        .description("Add up to 5 email addresses where we can contact you.")
                        .child(div().flex().flex_col().gap_4().children(rows))
                        .when_some(f.error("emails"), |set, error| set.child(Field::new().error(error)))
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    Button::new("form-array-add", "Add Email Address")
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .disabled(count >= MAX_EMAILS)
                                        .on_click(move |_, _, cx| {
                                            add.update(cx, |form, cx| {
                                                form.append(&field!(emails), Email::default(), cx)
                                            })
                                            .ok();
                                        }),
                                )
                                .child(
                                    Button::new("form-array-insert", "Insert at Top")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .disabled(count >= MAX_EMAILS)
                                        .on_click(move |_, _, cx| {
                                            insert
                                                .update(cx, |form, cx| {
                                                    form.insert(&field!(emails), 0, Email::default(), cx)
                                                })
                                                .ok();
                                        }),
                                ),
                        ),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-array-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-array-save", "Save").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
