//! Set Focus
//!
//! `set_focus(name)` moves focus to any bound control: a text input, or a select, radio group,
//! checkbox or switch given a handle from `form.focus_handle(...)`. A failed submit focuses the
//! first invalid field in schema order, here the select.
//! @order 11
//! @height 760

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::checkbox::Checkbox;
use crate::ui::field::Field;
use crate::ui::form::{boolean, debug_json, field, string, Form, FormExt, Schema};
use crate::ui::radio_group::RadioGroup;
use crate::ui::select::{Select, SelectOption};
use crate::ui::switch::Switch;
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Default, Debug, PartialEq)]
struct Invite {
    role: String,
    contact: String,
    name: String,
    terms: bool,
    digest: bool,
}

const ROLES: [(&str, &str); 3] = [("admin", "Admin"), ("editor", "Editor"), ("viewer", "Viewer")];
const CONTACTS: [(&str, &str); 2] = [("email", "Email"), ("phone", "Phone")];

/// The fields `set_focus` can reach, with the button label for each.
const TARGETS: [(&str, &str); 5] = [
    ("role", "Role"),
    ("contact", "Contact"),
    ("name", "Name"),
    ("terms", "Terms"),
    ("digest", "Digest"),
];

// The select comes first, so an empty submit focuses it rather than the text input.
fn invite_schema() -> Schema<Invite> {
    Schema::<Invite>::new()
        .field(field!(role), string().min(1, "Pick a role."))
        .field(field!(contact), string().min(1, "Pick how to reach them."))
        .field(field!(name), string().min(2, "Enter their name."))
        .field(field!(terms), boolean().accepted("They must accept the terms."))
}

pub fn form_set_focus(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-set-focus", cx, |_, _| {
        Form::new(Invite::default()).schema(invite_schema()).on_success(|values, _, cx| {
            toast(Toast::new("You submitted the following values:").code(debug_json(values)), cx)
        })
    });
    let role_open = window.use_keyed_state("form-set-focus-role-open", cx, |_, _| false);
    let name = form.input(field!(name), window, cx, |input| input.placeholder("Ada Lovelace"));
    let role_focus = form.focus_handle(&field!(role), window, cx);
    let contact_focus = form.focus_handle(&field!(contact), window, cx);
    let terms_focus = form.focus_handle(&field!(terms), window, cx);
    let digest_focus = form.focus_handle(&field!(digest), window, cx);
    // Which field has focus, to show next to the buttons.
    let focused = [&role_focus, &contact_focus, &terms_focus, &digest_focus]
        .into_iter()
        .zip(["role", "contact", "terms", "digest"])
        .find(|(handle, _)| handle.is_focused(window))
        .map(|(_, name)| name)
        .or_else(|| name.read(cx).is_focused(window).then_some("name"));
    let muted = cx.theme().muted_foreground;
    let f = form.read(cx);
    let values = f.values();

    let buttons = TARGETS.iter().fold(div().flex().flex_wrap().gap_2(), |row, (target, label)| {
        let form = form.clone();
        row.child(
            Button::new(SharedString::from(format!("form-set-focus-{target}")), *label)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .on_click(move |_, window, cx| {
                    form.set_focus(target, window, cx);
                }),
        )
    });

    let role = ROLES
        .iter()
        .fold(
            Select::new(
                "form-set-focus-role",
                (!values.role.is_empty()).then(|| SharedString::from(values.role.clone())),
                *role_open.read(cx),
            )
            .placeholder("Select a role")
            .width(px(384.))
            .focus_handle(role_focus)
            .invalid(f.invalid("role")),
            |select, (value, label)| select.option(SelectOption::new(*value, *label)),
        )
        .on_open_change(move |next, _, cx| {
            role_open.update(cx, |open, cx| {
                *open = *next;
                cx.notify();
            })
        })
        .on_change(form.on_change_with(field!(role), |role: &mut String, value: &SharedString| {
            *role = value.to_string()
        }));

    let contact = CONTACTS
        .iter()
        .fold(
            RadioGroup::new(
                "form-set-focus-contact",
                CONTACTS.iter().position(|(id, _)| *id == values.contact),
            )
            .horizontal(true)
            .focus_handle(contact_focus)
            .invalid(f.invalid("contact")),
            |group, (_, label)| group.option(*label),
        )
        .on_change(form.on_change_with(field!(contact), |contact: &mut String, ix: &usize| {
            if let Some((id, _)) = CONTACTS.get(*ix) {
                *contact = id.to_string();
            }
        }));

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Invite a teammate")
                .description("Focus any field from code, whatever kind of control it is.")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_5()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(buttons)
                                .child(div().text_xs().text_color(muted).child(match focused {
                                    Some(name) => format!("Focused: {name}"),
                                    None => "Focused: nothing".to_string(),
                                })),
                        )
                        .child(f.field("role").label("Role").child(role))
                        .child(f.field("contact").label("Contact method").child(contact))
                        .child(f.field("name").label("Name").child(name))
                        .child(
                            Field::new()
                                .when_some(f.error("terms"), |field, error| field.error(error))
                                .child(
                                    Checkbox::new("form-set-focus-terms", values.terms)
                                        .label("Accept the terms of service")
                                        .focus_handle(terms_focus)
                                        .invalid(f.invalid("terms"))
                                        .on_toggle(form.on_change(field!(terms))),
                                ),
                        )
                        .child(
                            Switch::new("form-set-focus-digest", values.digest)
                                .label("Send a weekly digest")
                                .focus_handle(digest_focus)
                                .on_toggle(form.on_change(field!(digest))),
                        ),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-set-focus-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-set-focus-save", "Send invite").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
