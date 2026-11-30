//! Select
//!
//! Controls that don't hold text read their value from `values()` and report changes through
//! `form.on_change_with(...)`. Pass `f.invalid(...)` to show the error state, and a handle
//! from `form.focus_handle(...)` so the form can focus the trigger.
//! @order 3
//! @height 360

use gpui::{div, prelude::*, px, App, SharedString, Window};

use crate::ui::button::{Button, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::form::{debug_json, field, string, Form, FormExt, Schema};
use crate::ui::select::{Select, SelectOption};
use crate::ui::toast::{toast, Toast, Toaster};

#[derive(Clone, Default, Debug, PartialEq)]
struct LanguagePreferences {
    language: String,
}

const SPOKEN_LANGUAGES: [(&str, &str); 7] = [
    ("en", "English"),
    ("es", "Spanish"),
    ("fr", "French"),
    ("de", "German"),
    ("it", "Italian"),
    ("zh", "Chinese"),
    ("ja", "Japanese"),
];

fn language_schema() -> Schema<LanguagePreferences> {
    Schema::<LanguagePreferences>::new().field(
        field!(language),
        string().min(1, "Please select your spoken language.").refine(
            |language| language != "auto",
            "Auto-detection is not allowed. Please select a specific language.",
        ),
    )
}

pub fn form_select(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-select", cx, |_, _| {
        Form::new(LanguagePreferences::default())
            .schema(language_schema())
            .on_success(|values, _, cx| {
                toast(
                    Toast::new("You submitted the following values:").code(debug_json(values)),
                    cx,
                )
            })
    });
    let open = window.use_keyed_state("form-select-open", cx, |_, _| false);
    let focus = form.focus_handle(&field!(language), window, cx);
    let f = form.read(cx);
    let language = &f.values().language;

    let select = Select::new(
        "form-select-language",
        (!language.is_empty()).then(|| SharedString::from(language.clone())),
        *open.read(cx),
    )
    .placeholder("Select")
    .width(px(120.))
    .focus_handle(focus)
    .invalid(f.invalid("language"))
    .option(SelectOption::new("auto", "Auto"))
    .separator();
    let select = SPOKEN_LANGUAGES
        .iter()
        .fold(select, |select, (value, label)| select.option(SelectOption::new(*value, *label)))
        .on_open_change(move |next, _, cx| {
            open.update(cx, |open, cx| {
                *open = *next;
                cx.notify();
            })
        })
        .on_change(form.on_change_with(field!(language), |language: &mut String, value: &SharedString| {
            *language = value.to_string()
        }));

    div()
        .w(px(512.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Language Preferences")
                .description("Select your preferred spoken language.")
                .child(
                    f.field("language")
                        .horizontal(true)
                        .label("Spoken Language")
                        .description("For best results, select the language you speak.")
                        .child(select),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-select-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-select-save", "Save").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
}
