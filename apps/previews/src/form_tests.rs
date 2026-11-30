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
    array, debug_json, field, string, CriteriaMode, FieldPath, Form, FormExt, Mode, Names, ResetFieldOptions,
    ResetOptions, ReValidateMode, Schema, SetValueOptions, SubmitState,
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
        .field(field!(name), string().min(3, "Too short.").refine(|name| !name.contains(' '), "No spaces."))
        .field(field!(rows), array().min(1, "Add a row."))
        .each(field!(rows), field!(email), string().email("Bad email."))
}

fn rows(emails: &[&str]) -> Vec<Row> {
    emails.iter().map(|email| Row { email: email.to_string() }).collect()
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
    let name: Vec<_> = all.iter().filter(|issue| issue.path.as_ref() == "name").map(|i| i.message.as_ref()).collect();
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
        form.update(cx, |form, cx| form.set_value(&field!(name), "a ".to_string(), window, cx))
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
        form.update(cx, |form, cx| form.set_value_with(&field!(name), "xy".to_string(), options, window, cx))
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
        form.update(cx, |form, cx| form.set_value(&field!(name), "alice".to_string(), window, cx))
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
    let paths = |cx: &mut VisualTestContext| -> Vec<String> { errors(&form, cx).into_iter().map(|(path, _)| path).collect() };
    assert_eq!(paths(cx), ["rows.0.email", "rows.2.email"]);
    let keys = cx.update(|_, cx| form.read(cx).keys(&path));

    // A server-style error on the valid row must move with it too.
    form.update(cx, |form, cx| form.set_error("rows.1.email", "Taken.", cx));
    form.update(cx, |form, cx| form.swap(&field!(rows), 0, 1, cx));
    assert_eq!(paths(cx), ["rows.0.email", "rows.1.email", "rows.2.email"]);
    assert_eq!(errors(&form, cx)[0].1, "Taken.");
    let swapped = cx.update(|_, cx| form.read(cx).keys(&path));
    assert_eq!(swapped, [keys[1], keys[0], keys[2]]);

    form.update(cx, |form, cx| form.insert(&field!(rows), 1, Row { email: "c@d.co".into() }, cx));
    // After a submit every change revalidates, so the empty-free new row adds no error.
    assert_eq!(errors(&form, cx).iter().map(|(p, m)| (p.as_str(), m.as_str())).collect::<Vec<_>>(), [
        ("rows.0.email", "Taken."),
        ("rows.2.email", "Bad email."),
        ("rows.3.email", "Bad email."),
    ]);

    form.update(cx, |form, cx| form.prepend(&field!(rows), Row { email: "e@f.co".into() }, cx));
    form.update(cx, |form, cx| form.remove(&field!(rows), 1, cx));
    assert_eq!(paths(cx), ["rows.2.email", "rows.3.email"]);

    form.update(cx, |form, cx| form.move_item(&field!(rows), 3, 0, cx));
    assert_eq!(paths(cx), ["rows.0.email", "rows.3.email"]);
    let values = cx.update(|_, cx| form.read(cx).values().rows.clone());
    assert_eq!(values, rows(&["worse", "e@f.co", "c@d.co", "bad"]));

    cx.update(|window, cx| {
        form.update(cx, |form, cx| form.update(&field!(rows), 0, Row { email: "ok@ok.co".into() }, window, cx))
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
        if name == "taken" { Err("That name is taken.".into()) } else { Ok(()) }
    });
    let form = cx.update(|_, cx| cx.new(|_| Form::new(Values::default()).schema(schema).mode(Mode::OnChange)));

    // Too short: the async check doesn't run.
    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(name), "ta".to_string(), window, cx)));
    assert!(!cx.update(|_, cx| form.read(cx).is_validating()));

    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(name), "taken".to_string(), window, cx)));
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
    let form = new_form(cx, |form| form.mode(Mode::OnChange).delay_error(Duration::from_millis(300)));
    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(name), "a".to_string(), window, cx)));
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(name), "ab".to_string(), window, cx)));
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    // The second change restarted the wait.
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert!(cx.update(|_, cx| form.read(cx).invalid("name")));
    // Fixing it clears the error at once.
    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(name), "abc".to_string(), window, cx)));
    assert!(!cx.update(|_, cx| form.read(cx).invalid("name")));
}

#[gpui::test]
fn watch_reports_changes(cx: &mut TestAppContext) {
    let cx = cx.add_empty_window();
    let form = new_form(cx, |form| form);
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    let _subscription = cx.update(|_, cx| {
        let seen = seen.clone();
        form.watch(field!(name), cx, move |name: &String, _| seen.borrow_mut().push(name.clone()))
    });
    // Each change is delivered once its update ends, with the value at that time.
    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(name), "a".to_string(), window, cx)));
    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(agree), true, window, cx)));
    cx.update(|window, cx| form.update(cx, |form, cx| form.set_value(&field!(name), "ab".to_string(), window, cx)));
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
            invalid.borrow_mut().extend(issues.iter().map(|issue| issue.path.to_string()))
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
