//! Array Row Controls
//!
//! A select on every row of an array field. `item_focus_handle` keys each row's handle by the
//! row's stable key, so it moves with the row, and a failed submit can focus the select of the
//! row that needs a role.
//! @order 14
//! @height 560

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::icons::{icon, X};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::form::{debug_json, field, string, Form, FormExt, Schema};
use crate::ui::select::{Select, SelectOption};
use crate::ui::toast::{toast, Toast, Toaster};

const ROLES: [(&str, &str); 3] = [("admin", "Admin"), ("editor", "Editor"), ("viewer", "Viewer")];

#[derive(Clone, Default, Debug, PartialEq)]
struct Member {
    name: String,
    role: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Team {
    members: Vec<Member>,
}

fn team_schema() -> Schema<Team> {
    Schema::<Team>::new()
        .each(field!(members), field!(name), string().min(1, "Enter a name."))
        .each(field!(members), field!(role), string().min(1, "Pick a role."))
}

pub fn form_array_controls(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-array-controls", cx, |_, _| {
        Form::new(Team {
            members: vec![
                Member { name: "Ada Lovelace".into(), role: "admin".into() },
                Member { name: "Grace Hopper".into(), role: String::new() },
            ],
        })
        .schema(team_schema())
        .on_success(|values, _, cx| {
            toast(Toast::new("You submitted the following values:").code(debug_json(values)), cx)
        })
    });
    let muted = cx.theme().muted_foreground;
    let keys = form.read(cx).keys(&field!(members));
    let count = keys.len();

    let rows: Vec<_> = keys
        .into_iter()
        .enumerate()
        .map(|(ix, key)| {
            let name = form.item_input(key, field!(members[ix].name), window, cx, |input| input.placeholder("Name"));
            // Keyed by the row, so the handle (and the open list) stay with the row as rows move.
            let role_focus = form.item_focus_handle(key, &field!(members[ix].role), window, cx);
            let open = window.use_keyed_state(("form-array-controls-open", key), cx, |_, _| false);
            let f = form.read(cx);
            let role = f.get_value(&field!(members[ix].role)).cloned().unwrap_or_default();
            let role_path = format!("members.{ix}.role");
            let name_path = format!("members.{ix}.name");
            let select = ROLES
                .iter()
                .fold(
                    Select::new(
                        ("form-array-controls-role", key),
                        (!role.is_empty()).then(|| SharedString::from(role)),
                        *open.read(cx),
                    )
                    .placeholder("Role")
                    .width(px(128.))
                    .focus_handle(role_focus)
                    .invalid(f.invalid(&role_path)),
                    |select, (value, label)| select.option(SelectOption::new(*value, *label)),
                )
                .on_open_change(move |next, _, cx| {
                    open.update(cx, |open, cx| {
                        *open = *next;
                        cx.notify();
                    })
                })
                .on_change(form.on_change_with(field!(members[ix].role), |role: &mut String, value: &SharedString| {
                    *role = value.to_string()
                }));
            let error = f.error(&name_path).or_else(|| f.error(&role_path));
            let remove = form.downgrade();
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().flex_1().child(name))
                        .child(select)
                        .child(
                            Button::new(("form-array-controls-remove", key), "")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .icon_only()
                                .disabled(count == 1)
                                .leading(icon(X).text_color(muted))
                                .on_click(move |_, _, cx| {
                                    remove.update(cx, |form, cx| form.remove(&field!(members), ix, cx)).ok();
                                }),
                        ),
                )
                .when_some(error, |row, error| {
                    row.child(div().text_sm().text_color(cx.theme().destructive).child(error))
                })
        })
        .collect();
    let add = form.downgrade();

    div()
        .w(px(480.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Team")
                .description("Everyone on the team needs a role.")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .children(rows)
                        .child(
                            div().flex().child(
                                Button::new("form-array-controls-add", "Add Member")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        add.update(cx, |form, cx| form.append(&field!(members), Member::default(), cx))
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
                            Button::new("form-array-controls-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-array-controls-save", "Save").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
