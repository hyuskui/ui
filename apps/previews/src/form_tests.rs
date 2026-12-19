//! Native tests for registry/ui/form.rs. They live here rather than in form.rs, which users
//! copy into crates without gpui's test-support. Run them on macOS with:
//!
//! ```sh
//! cargo test --features gpui_platform/runtime_shaders,gpui/test-support
//! ```
//! (`runtime_shaders` skips the build-time Metal compile, which needs the Metal toolchain.)

use std::time::Duration;

use gpui::{AppContext as _, Entity, FocusHandle, SharedString, TestAppContext, VisualTestContext};

use crate::ui::form::{
    CriteriaMode, FieldPath, Form, FormExt, Mode, Names, ReValidateMode, ResetFieldOptions, ResetOptions, Schema,
    SetValueOptions, SubmitState, array, debug_json, field, string,
};

#[derive(Clone, Debug, Default, PartialEq)]
struct Row {
    email: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Values {
    name: String,
    rows: Vec<Row>,
    plan: Option<String>,
    agree: bool,
}

fn schema() -> Schema<Values> {
    Schema::<Values>::new()
        .field(
            field!(name),
            string()
                .min(3, "Too short.")
                .refine(|name| !name.contains(' '), "No spaces."),
        )
        .field(field!(rows), array().min(1, "Add a row."))
        .each(field!(rows), field!(email), string().email("Bad email."))
}

fn rows(emails: &[&str]) -> Vec<Row> {
    emails
        .iter()
        .map(|email| Row {
            email: email.to_string(),
        })
        .collect()
}

fn new_form(cx: &mut VisualTestContext, build: impl FnOnce(Form<Values>) -> Form<Values>) -> Entity<Form<Values>> {
    cx.update(|_, cx| cx.new(|_| build(Form::new(Values::default()).schema(schema()))))
}

fn errors(form: &Entity<Form<Values>>, cx: &mut VisualTestContext) -> Vec<(String, String)> {
    cx.update(|_, cx| {
        form.read(cx)
            .errors()
            .map(|issue| (issue.path.to_string(), issue.message.to_string()))
            .collect()
    })
}

#[test]
fn debug_json_reads_debug_output() {
    #[derive(Debug)]
    enum Period {
        Monthly,
    }
    #[derive(Debug)]
    #[allow(dead_code)]
    struct Prefs {
        plan: String,
        period: Period,
        addons: Vec<&'static str>,
        seats: Option<u32>,
        coupon: Option<String>,
        note: String,
        empty: Vec<u8>,
    }
    let prefs = Prefs {
        plan: "pro".into(),
        period: Period::Monthly,
        addons: vec!["analytics", "backup"],
        seats: Some(3),
        coupon: None,
        note: "say \"hi\"".into(),
        empty: Vec::new(),
    };
    assert_eq!(
        debug_json(&prefs),
        r#"{
  "plan": "pro",
  "period": "Monthly",
  "addons": [
    "analytics",
    "backup"
  ],
  "seats": 3,
  "coupon": null,
  "note": "say \"hi\"",
  "empty": []
}"#
    );
    assert_eq!(debug_json(&true), "true");
    assert_eq!(debug_json(&-1.5f32), "-1.5");
}

#[test]
fn criteria_mode_all_keeps_every_message() {
    let values = Values {
        name: "a ".into(),
        ..Values::default()
    };
    let first = schema().validate_with(&values, CriteriaMode::FirstError);
    let all = schema().validate_with(&values, CriteriaMode::All);
    assert_eq!(first.iter().filter(|issue| issue.path.as_ref() == "name").count(), 1);
    let name: Vec<_> = all
        .iter()
        .filter(|issue| issue.path.as_ref() == "name")
        .map(|i| i.message.as_ref())
        .collect();
    assert_eq!(name, ["Too short.", "No spaces."]);
}

#[gpui::test]
fn trigger_validates_named_fields_only(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| form);
    let passed = form.update(cx, |form, cx| form.trigger("name", cx).now());
    assert_eq!(passed, Some(false));
    assert_eq!(errors(&form, cx), [("name".into(), "Too short.".into())]);

    let passed = form.update(cx, |form, cx| form.trigger(Names::All, cx).now());
    assert_eq!(passed, Some(false));
    assert_eq!(errors(&form, cx).len(), 2);

    form.update(cx, |form, cx| form.clear_errors_of(["name"], cx));
    assert_eq!(errors(&form, cx), [("rows".into(), "Add a row.".into())]);
}

#[gpui::test]
fn criteria_all_on_the_form(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| form.criteria_mode(CriteriaMode::All).mode(Mode::OnChange));
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "a ".to_string(), window, cx)
        })
    });
    let messages = cx.update(|_, cx| form.read(cx).error_messages("name"));
    assert_eq!(messages, ["Too short.", "No spaces."]);
}

#[gpui::test]
fn set_value_options_and_dirty_fields(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| form);
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value_with(&field!(name), "x".to_string(), SetValueOptions::default(), window, cx)
        })
    });
    cx.update(|_, cx| {
        let form = form.read(cx);
        assert!(form.dirty_fields().is_empty());
        assert!(form.touched_fields().is_empty());
        assert!(form.errors().next().is_none());
    });

    let options = SetValueOptions {
        should_validate: true,
        should_dirty: true,
        should_touch: true,
    };
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value_with(&field!(name), "xy".to_string(), options, window, cx)
        })
    });
    cx.update(|_, cx| {
        let form = form.read(cx);
        assert_eq!(form.dirty_fields(), [SharedString::from("name")]);
        assert_eq!(form.touched_fields(), [SharedString::from("name")]);
        let state = form.get_field_state("name");
        assert!(state.invalid && state.is_dirty && state.is_touched && !state.is_validating);
        assert_eq!(state.error.as_deref(), Some("Too short."));
    });

    // Back to the default is no longer dirty.
    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(name), String::new(), window, cx)));
    assert!(cx.update(|_, cx| form.read(cx).dirty_fields().is_empty()));
}

#[gpui::test]
fn re_validate_mode_on_submit_waits_for_the_next_submit(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| form.re_validate_mode(ReValidateMode::OnSubmit));
    cx.update(|window, cx| form.update(cx, |form, cx| form.submit(window, cx)));
    assert_eq!(cx.update(|_, cx| form.read(cx).state()), SubmitState::Failed);
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "alice".to_string(), window, cx)
        })
    });
    // Fixed, but the error stays until the next submit.
    assert!(cx.update(|_, cx| form.read(cx).invalid("name")));
    cx.update(|window, cx| form.update(cx, |form, cx| form.submit(window, cx)));
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
}

#[gpui::test]
fn array_errors_follow_their_rows(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| form);
    let path: FieldPath<Values, Vec<Row>> = field!(rows);
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "alice".to_string(), window, cx);
            form.replace(&field!(rows), rows(&["bad", "a@b.co", "worse"]), window, cx);
            form.submit(window, cx);
        })
    });
    let paths =
        |cx: &mut VisualTestContext| -> Vec<String> { errors(&form, cx).into_iter().map(|(path, _)| path).collect() };
    assert_eq!(paths(cx), ["rows.0.email", "rows.2.email"]);
    let keys = cx.update(|_, cx| form.read(cx).keys(&path));

    // A server-style error on the valid row must move with it too.
    form.update(cx, |form, cx| form.set_error("rows.1.email", "Taken.", cx));
    form.update(cx, |form, cx| form.swap(&field!(rows), 0, 1, cx));
    assert_eq!(paths(cx), ["rows.0.email", "rows.1.email", "rows.2.email"]);
    assert_eq!(errors(&form, cx)[0].1, "Taken.");
    let swapped = cx.update(|_, cx| form.read(cx).keys(&path));
    assert_eq!(swapped, [keys[1], keys[0], keys[2]]);

    form.update(cx, |form, cx| {
        form.insert(&field!(rows), 1, Row { email: "c@d.co".into() }, cx)
    });
    // After a submit every change revalidates, so the empty-free new row adds no error.
    assert_eq!(
        errors(&form, cx)
            .iter()
            .map(|(p, m)| (p.as_str(), m.as_str()))
            .collect::<Vec<_>>(),
        [
            ("rows.0.email", "Taken."),
            ("rows.2.email", "Bad email."),
            ("rows.3.email", "Bad email."),
        ]
    );

    form.update(cx, |form, cx| {
        form.prepend(&field!(rows), Row { email: "e@f.co".into() }, cx)
    });
    form.update(cx, |form, cx| form.remove(&field!(rows), 1, cx));
    assert_eq!(paths(cx), ["rows.2.email", "rows.3.email"]);

    form.update(cx, |form, cx| form.move_item(&field!(rows), 3, 0, cx));
    assert_eq!(paths(cx), ["rows.0.email", "rows.3.email"]);
    let values = cx.update(|_, cx| form.read(cx).values().rows.clone());
    assert_eq!(values, rows(&["worse", "e@f.co", "c@d.co", "bad"]));

    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.update(
                &field!(rows),
                0,
                Row {
                    email: "ok@ok.co".into(),
                },
                window,
                cx,
            )
        })
    });
    assert_eq!(paths(cx), ["rows.3.email"]);
}

#[gpui::test]
fn reset_options(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| form);
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "al".to_string(), window, cx);
            form.submit(window, cx);
        })
    });

    let keep = ResetOptions {
        keep_errors: true,
        keep_dirty: true,
        keep_values: true,
        keep_submit_count: true,
        ..ResetOptions::default()
    };
    let loaded = Values {
        name: "loaded".into(),
        rows: rows(&["a@b.co"]),
        ..Values::default()
    };
    cx.update(|window, cx| form.update(cx, |form, cx| form.reset_with(Some(loaded.clone()), keep, window, cx)));
    cx.update(|_, cx| {
        let form = form.read(cx);
        assert_eq!(form.values().name, "al");
        assert_eq!(form.default_values(), &loaded);
        assert_eq!(form.submit_count(), 1);
        assert!(form.invalid("name"));
        assert_eq!(form.dirty_fields(), [SharedString::from("name")]);
    });

    cx.update(|window, cx| form.update(cx, |form, cx| form.reset(window, cx)));
    cx.update(|_, cx| {
        let form = form.read(cx);
        assert_eq!(form.values(), &loaded);
        assert_eq!(form.submit_count(), 0);
        assert!(!form.is_submitted() && form.errors().next().is_none() && form.dirty_fields().is_empty());
    });

    // reset_field with a new default.
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "changed".to_string(), window, cx);
            let options = ResetFieldOptions {
                default_value: Some("fresh".to_string()),
                ..ResetFieldOptions::default()
            };
            form.reset_field(&field!(name), options, window, cx);
        })
    });
    cx.update(|_, cx| {
        let form = form.read(cx);
        assert_eq!(form.values().name, "fresh");
        assert_eq!(form.default_values().name, "fresh");
        assert!(form.dirty_fields().is_empty());
    });
}

#[gpui::test]
fn async_validation_runs_after_sync_rules_pass(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let schema = schema().field_async(field!(name), |name: String, cx| async move {
        cx.background_executor().timer(Duration::from_millis(500)).await;
        if name == "taken" {
            Err("That name is taken.".into())
        } else {
            Ok(())
        }
    });
    let form = cx.update(|_, cx| cx.new(|_| Form::new(Values::default()).schema(schema).mode(Mode::OnChange)));

    // Too short: the async check doesn't run.
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "ta".to_string(), window, cx)
        })
    });
    assert!(!cx.update(|_, cx| form.read(cx).is_validating()));

    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "taken".to_string(), window, cx)
        })
    });
    cx.update(|_, cx| {
        let form = form.read(cx);
        assert!(form.is_validating() && form.get_field_state("name").is_validating);
        assert!(!form.invalid("name") && !form.is_valid());
    });
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let form = form.read(cx);
        assert!(!form.is_validating());
        assert_eq!(form.error("name").as_deref(), Some("That name is taken."));
    });

    // Submit waits for the async check before running on_success.
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "alice".to_string(), window, cx);
            form.set_value(&field!(rows), rows(&["a@b.co"]), window, cx);
            form.submit(window, cx);
        })
    });
    assert!(cx.update(|_, cx| form.read(cx).is_submitting()));
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let form = form.read(cx);
        assert!(form.is_submit_successful() && form.is_valid() && !form.is_submitting());
    });
}

#[gpui::test]
fn delay_error_hides_new_errors_until_typing_pauses(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| {
        form.mode(Mode::OnChange).delay_error(Duration::from_millis(300))
    });
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "a".to_string(), window, cx)
        })
    });
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "ab".to_string(), window, cx)
        })
    });
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    // The second change restarted the wait.
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert!(cx.update(|_, cx| form.read(cx).invalid("name")));
    // Fixing it clears the error at once.
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "abc".to_string(), window, cx)
        })
    });
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
}

#[gpui::test]
fn watch_reports_changes(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| form);
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    let _subscription = cx.update(|_, cx| {
        let seen = seen.clone();
        form.watch(field!(name), cx, move |name: &String, _| {
            seen.borrow_mut().push(name.clone())
        })
    });
    // Each change is delivered once its update ends, with the value at that time.
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "a".to_string(), window, cx)
        })
    });
    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(agree), true, window, cx)));
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "ab".to_string(), window, cx)
        })
    });
    cx.update(|window, cx| form.update(cx, |form, cx| form.reset(window, cx)));
    cx.run_until_parked();
    assert_eq!(*seen.borrow(), ["a", "ab", ""]);
}

#[gpui::test]
fn submit_focuses_the_first_invalid_control_of_any_kind(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let invalid = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let on_invalid = {
        let invalid = invalid.clone();
        move |issues: &[crate::ui::form::Issue], _: &mut gpui::Window, _: &mut gpui::App| {
            invalid
                .borrow_mut()
                .extend(issues.iter().map(|issue| issue.path.to_string()))
        }
    };
    // `plan` comes first in the schema, so it gets focus even though `name` is a text field.
    let schema = Schema::<Values>::new()
        .field(field!(plan), crate::ui::form::optional().required("Pick a plan."))
        .field(field!(name), string().min(3, "Too short."));
    let form = cx.update(|_, cx| cx.new(|_| Form::new(Values::default()).schema(schema).on_invalid(on_invalid)));
    let (name, plan, agree): (_, FocusHandle, FocusHandle) = cx.update(|window, cx| {
        (
            form.input(field!(name), window, cx, |input| input),
            form.focus_handle(&field!(plan), window, cx),
            form.focus_handle(&field!(agree), window, cx),
        )
    });
    cx.update(|window, cx| form.update(cx, |form, cx| form.submit(window, cx)));
    assert_eq!(*invalid.borrow(), ["plan", "name"]);
    assert!(cx.update(|window, _| plan.is_focused(window)));

    assert!(cx.update(|window, cx| form.set_focus("agree", window, cx)));
    assert!(cx.update(|window, _| agree.is_focused(window)));
    assert!(cx.update(|window, cx| form.set_focus("name", window, cx)));
    assert!(cx.update(|window, cx| name.read(cx).is_focused(window)));
    assert!(!cx.update(|window, cx| form.set_focus("missing", window, cx)));

    // A disabled form ignores submits.
    form.update(cx, |form, cx| form.set_disabled(true, cx));
    cx.update(|window, cx| form.update(cx, |form, cx| form.submit(window, cx)));
    assert_eq!(cx.update(|_, cx| form.read(cx).submit_count()), 1);
    assert!(cx.update(|_, cx| name.read(cx).is_disabled()));
}

#[gpui::test]
fn handle_submit_with_does_not_replace_the_forms_handlers(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc};
    let cx = cx.add_empty_window();
    let (own, button) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let form = {
        let own = own.clone();
        cx.update(|_, cx| {
            cx.new(|_| {
                Form::new(Values {
                    name: "alice".into(),
                    rows: rows(&["a@b.co"]),
                    ..Values::default()
                })
                .schema(schema())
                .on_success(move |_, _, _| own.set(own.get() + 1))
            })
        })
    };
    let click = {
        let button = button.clone();
        form.handle_submit_with(move |_, _, _| button.set(button.get() + 1), |_, _, _| {})
    };
    cx.update(|window, cx| click(&gpui::ClickEvent::default(), window, cx));
    cx.update(|window, cx| form.update(cx, |form, cx| form.submit(window, cx)));
    assert_eq!((own.get(), button.get()), (1, 1));
}

/// Renders a field the way hyuskui's select, combobox and date picker do: the field's focus
/// handle tracks a wrapper around a `Popover`, whose list renders deferred inside it. A second
/// field takes focus when the user leaves.
struct PopupFields {
    form: Entity<Form<Values>>,
    list: FocusHandle,
    open: bool,
}

impl gpui::Render for PopupFields {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        use gpui::{InteractiveElement as _, ParentElement as _, Styled as _, div, px};
        let plan = self.form.focus_handle(&field!(plan), window, cx);
        let agree = self.form.focus_handle(&field!(agree), window, cx);
        div()
            .size_full()
            .child(
                div().flex().track_focus(&plan).child(
                    crate::ui::popover::Popover::new("plan-popover", self.open)
                        .trigger(div().w(px(80.)).h(px(20.)).child("Plan"))
                        .child(div().track_focus(&self.list).child("Pro")),
                ),
            )
            .child(div().track_focus(&agree).child("Agree"))
    }
}

/// Draws a few frames, so focus changes reach their listeners and deferred content mounts.
/// GPUI reports focus only in the active window.
fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.activate_window());
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

#[gpui::test]
fn focus_inside_a_fields_popup_is_not_a_blur(cx: &mut TestAppContext) {
    cx.update(crate::theme::init);
    let schema = Schema::<Values>::new().field(field!(plan), crate::ui::form::optional().required("Pick a plan."));
    let form = cx.update(|cx| cx.new(|_| Form::new(Values::default()).schema(schema).mode(Mode::OnBlur)));
    let view_form = form.clone();
    let (view, cx) = cx.add_window_view(move |_, cx| PopupFields {
        form: view_form,
        list: cx.focus_handle(),
        open: false,
    });
    let plan = cx.update(|window, cx| form.focus_handle(&field!(plan), window, cx));
    cx.update(|window, cx| window.focus(&plan, cx));
    redraw(cx);
    view.update(cx, |view, cx| {
        view.open = true;
        cx.notify();
    });
    redraw(cx);
    // Opening the list moves focus into it, which is still inside the field.
    let list = view.read_with(cx, |view, _| view.list.clone());
    cx.update(|window, cx| window.focus(&list, cx));
    redraw(cx);
    cx.update(|window, cx| {
        assert!(list.is_focused(window) && plan.contains_focused(window, cx));
        let form = form.read(cx);
        assert!(!form.touched("plan") && !form.invalid("plan"));
    });

    // Leaving for another field is the blur: touched, and validated in OnBlur mode.
    view.update(cx, |view, cx| {
        view.open = false;
        cx.notify();
    });
    let agree = cx.update(|window, cx| form.focus_handle(&field!(agree), window, cx));
    cx.update(|window, cx| window.focus(&agree, cx));
    redraw(cx);
    cx.update(|_, cx| {
        let form = form.read(cx);
        assert!(form.touched("plan"));
        assert_eq!(form.error("plan").as_deref(), Some("Pick a plan."));
    });
}

struct NameField {
    input: Entity<crate::ui::input::TextInput>,
    button: FocusHandle,
}

impl gpui::Render for NameField {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        use gpui::{InteractiveElement as _, ParentElement as _, div};
        div()
            .child(self.input.clone())
            .child(div().track_focus(&self.button).child("Save"))
    }
}

#[gpui::test]
fn a_pointer_submit_blurs_the_focused_field(cx: &mut TestAppContext) {
    cx.update(crate::theme::init);
    let form = cx.update(|cx| cx.new(|_| Form::new(Values::default()).schema(schema()).mode(Mode::OnTouched)));
    let view_form = form.clone();
    let (view, cx) = cx.add_window_view(move |window, cx| NameField {
        input: view_form.input(field!(name), window, cx, |input| input),
        button: cx.focus_handle(),
    });
    let (input, button) = view.read_with(cx, |view, _| (view.input.clone(), view.button.clone()));
    let click = form.handle_submit();

    // Enter in the field submits without leaving it, so it isn't touched, as in a browser.
    let handle = cx.update(|_, cx| gpui::Focusable::focus_handle(input.read(cx), cx));
    cx.update(|window, cx| window.focus(&handle, cx));
    redraw(cx);
    cx.update(|window, cx| form.update(cx, |form, cx| form.submit(window, cx)));
    redraw(cx);
    assert!(!cx.update(|_, cx| form.read(cx).touched("name")));

    // A mouse press on Save moves focus to it, and the failed submit moves focus straight back,
    // all within one frame. The field still blurred, so it is touched, as react-hook-form's
    // onBlur would have marked it.
    cx.update(|window, cx| {
        window.focus(&button, cx);
        click(&gpui::ClickEvent::Mouse(Default::default()), window, cx);
    });
    redraw(cx);
    cx.update(|window, cx| {
        assert!(handle.is_focused(window));
        let form = form.read(cx);
        assert_eq!(form.touched_fields(), ["name"]);
        assert_eq!(form.submit_count(), 2);
    });
    // Submitted, so the field revalidates on change and the error clears once it's fixed.
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "alice".to_string(), window, cx)
        })
    });
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
}

#[gpui::test]
fn set_focus_reaches_array_row_controls_and_owned_handles(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = cx.update(|_, cx| {
        cx.new(|_| {
            Form::new(Values {
                rows: rows(&["a@b.co", "c@d.co", "e@f.co"]),
                ..Values::default()
            })
            .schema(schema())
        })
    });
    let handles = |cx: &mut VisualTestContext| -> Vec<FocusHandle> {
        cx.update(|window, cx| {
            let keys = form.read(cx).keys(&field!(rows));
            keys.into_iter()
                .enumerate()
                .map(|(ix, key)| form.item_focus_handle(key, &field!(rows[ix].email), window, cx))
                .collect()
        })
    };
    let before = handles(cx);
    form.update(cx, |form, cx| form.swap(&field!(rows), 0, 2, cx));
    // Each row keeps its handle; set_focus finds it by the row's new path.
    assert_eq!(handles(cx), [before[2].clone(), before[1].clone(), before[0].clone()]);
    assert!(cx.update(|window, cx| form.set_focus("rows.0.email", window, cx)));
    assert!(cx.update(|window, _| before[2].is_focused(window)));

    form.update(cx, |form, cx| form.remove(&field!(rows), 0, cx));
    assert!(!cx.update(|window, cx| form.set_focus("rows.2.email", window, cx)));
    assert!(cx.update(|window, cx| form.set_focus("rows.1.email", window, cx)));
    assert!(cx.update(|window, _| before[0].is_focused(window)));

    // A failed submit focuses the row with the bad value.
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(rows[1].email), "bad".to_string(), window, cx);
            form.set_value(&field!(name), "alice".to_string(), window, cx);
        })
    });
    cx.update(|window, cx| form.set_focus("rows.0.email", window, cx));
    cx.update(|window, cx| form.update(cx, |form, cx| form.submit(window, cx)));
    assert!(cx.update(|window, _| before[0].is_focused(window)));

    // A control that owns its handle, like an OTP input, registers it.
    let otp = cx.update(|_, cx| cx.new(|cx| crate::ui::input_otp::InputOtp::new(6, cx)));
    let otp_handle = cx.update(|_, cx| gpui::Focusable::focus_handle(otp.read(cx), cx));
    cx.update(|window, cx| form.register_focus(&field!(name), otp_handle.clone(), window, cx));
    assert!(cx.update(|window, cx| form.set_focus("name", window, cx)));
    assert!(cx.update(|window, _| otp_handle.is_focused(window)));
}

#[gpui::test]
fn reset_keep_dirty_values_keeps_what_the_user_changed(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = cx.update(|_, cx| {
        cx.new(|_| {
            Form::new(Values {
                rows: rows(&["a@b.co", "c@d.co"]),
                ..Values::default()
            })
            .schema(schema())
        })
    });
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "typed".to_string(), window, cx);
            form.set_value(&field!(rows[1].email), "mine@x.co".to_string(), window, cx);
        })
    });
    let server = Values {
        name: "server".into(),
        rows: rows(&["s1@x.co", "s2@x.co", "s3@x.co"]),
        plan: Some("pro".into()),
        agree: true,
    };
    let options = ResetOptions {
        keep_dirty_values: true,
        ..Default::default()
    };
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.reset_with(Some(server.clone()), options, window, cx)
        })
    });
    cx.update(|_, cx| {
        let form = form.read(cx);
        let values = form.values();
        assert_eq!(values.name, "typed");
        assert_eq!(values.rows, rows(&["s1@x.co", "mine@x.co", "s3@x.co"]));
        assert_eq!((values.plan.as_deref(), values.agree), (Some("pro"), true));
        assert_eq!(form.default_values(), &server);
        assert_eq!(form.dirty_fields(), ["name", "rows.1.email"]);
    });

    // Once rows have moved, a dirty row field goes with its whole array.
    form.update(cx, |form, cx| form.swap(&field!(rows), 0, 1, cx));
    let newer = Values {
        rows: rows(&["n@x.co"]),
        ..server.clone()
    };
    cx.update(|window, cx| form.update(cx, |form, cx| form.reset_with(Some(newer), options, window, cx)));
    cx.update(|_, cx| {
        let values = form.read(cx).values().clone();
        assert_eq!(values.rows, rows(&["mine@x.co", "s1@x.co", "s3@x.co"]));
        assert_eq!(values.name, "typed");
    });
}

#[gpui::test]
fn delay_error_does_not_hold_back_submit_errors(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| {
        form.mode(Mode::OnChange).delay_error(Duration::from_millis(300))
    });
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "a".to_string(), window, cx)
        })
    });
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
    // Like react-hook-form, whose handleSubmit sets errors directly: they show at once.
    cx.update(|window, cx| form.update(cx, |form, cx| form.submit(window, cx)));
    assert_eq!(
        errors(&form, cx),
        [
            ("name".into(), "Too short.".into()),
            ("rows".into(), "Add a row.".into())
        ]
    );
    // trigger is just as direct.
    form.update(cx, |form, cx| form.clear_errors(cx));
    assert_eq!(form.update(cx, |form, cx| form.trigger("name", cx).now()), Some(false));
    assert!(cx.update(|_, cx| form.read(cx).invalid("name")));

    // Revalidating on change after the submit still waits before a new error shows.
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "abc".to_string(), window, cx)
        })
    });
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.set_value(&field!(name), "a bc".to_string(), window, cx)
        })
    });
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
    cx.executor().advance_clock(Duration::from_millis(350));
    cx.run_until_parked();
    assert_eq!(
        cx.update(|_, cx| form.read(cx).error("name")).as_deref(),
        Some("No spaces.")
    );
}

#[gpui::test]
fn async_checks_on_one_field_run_in_order(cx: &mut TestAppContext) {
    use std::{cell::RefCell, rc::Rc};
    let cx = cx.add_empty_window();
    let log = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let run = |criteria: CriteriaMode, cx: &mut VisualTestContext| -> Vec<String> {
        let (first, second) = (log.clone(), log.clone());
        let schema = Schema::<Values>::new()
            .field_async(field!(name), move |_: String, cx| {
                let log = first.clone();
                async move {
                    log.borrow_mut().push("first started");
                    cx.background_executor().timer(Duration::from_millis(100)).await;
                    log.borrow_mut().push("first done");
                    Err("Taken.".into())
                }
            })
            .field_async(field!(name), move |_: String, _| {
                let log = second.clone();
                async move {
                    log.borrow_mut().push("second started");
                    Err("Reserved.".into())
                }
            });
        let form = cx.update(|_, cx| cx.new(|_| Form::new(Values::default()).schema(schema).criteria_mode(criteria)));
        form.update(cx, |form, cx| {
            form.trigger("name", cx);
        });
        cx.executor().advance_clock(Duration::from_millis(50));
        cx.run_until_parked();
        // Like react-hook-form's `validate: { a, b }`: one at a time, in order.
        assert_eq!(*log.borrow(), ["first started"]);
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
        cx.update(|_, cx| {
            form.read(cx)
                .error_messages("name")
                .iter()
                .map(|m| m.to_string())
                .collect()
        })
    };
    // The first failure ends the run, as in react-hook-form's built-in validation.
    assert_eq!(run(CriteriaMode::FirstError, cx), ["Taken."]);
    assert_eq!(*log.borrow(), ["first started", "first done"]);
    log.borrow_mut().clear();
    // With every criterion wanted, the rest run after it.
    assert_eq!(run(CriteriaMode::All, cx), ["Taken.", "Reserved."]);
    assert_eq!(*log.borrow(), ["first started", "first done", "second started"]);
}

/// Text is clipped to its line, so a line shorter than the font cuts the tails off g, p and y.
#[gpui::test]
fn input_grows_to_fit_its_font_size(cx: &mut TestAppContext) {
    use crate::ui::{input::TextInput, input_group::InputGroup};
    use gpui::{Context, IntoElement, ParentElement, Render, Window, div, px};

    struct Fields(Vec<(&'static str, Entity<TextInput>, bool)>);
    impl Render for Fields {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().children(self.0.iter().map(|(name, input, group)| {
                let field = match group {
                    true => InputGroup::new(input.clone()).into_any_element(),
                    false => input.clone().into_any_element(),
                };
                gpui::InteractiveElement::debug_selector(div(), || name.to_string()).child(field)
            }))
        }
    }

    cx.update(|cx| cx.set_global(crate::theme::Theme::light()));
    let (_, cx) = cx.add_window_view(|_, cx| {
        let mut field = |size: f32, bare: bool| {
            cx.new(|cx| {
                let input = TextInput::new(cx).font_size(px(size));
                if bare { input.bare() } else { input }
            })
        };
        Fields(vec![
            ("framed-14", field(14., false), false),
            ("framed-20", field(20., false), false),
            ("framed-28", field(28., false), false),
            ("bare-14", field(14., true), false),
            ("bare-28", field(28., true), false),
            ("group-14", field(14., false), true),
            ("group-28", field(28., false), true),
        ])
    });
    cx.run_until_parked();
    let mut height = |name: &'static str| f32::from(cx.debug_bounds(name).unwrap().size.height);

    // The default size keeps shadcn's heights.
    assert_eq!(
        (height("framed-14"), height("bare-14"), height("group-14")),
        (32., 20., 32.)
    );
    // Geist needs 1.3 times the font size; a frame adds 4px of padding and 1px of border each side.
    assert!(height("framed-20") >= 20. * 1.3 + 10.);
    assert!(height("framed-28") >= 28. * 1.3 + 10.);
    assert!(height("bare-28") >= 28. * 1.3);
    assert!(height("group-28") >= 28. * 1.3 + 10.);
}
