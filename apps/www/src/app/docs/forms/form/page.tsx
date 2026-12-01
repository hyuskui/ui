import type { Metadata } from "next";

import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, H3, P } from "@/components/docs-page";
import { excerpt, FormDemo, FormExample, formItem } from "@/components/form-example";
import { pageMetadata } from "@/lib/metadata";

const description =
  "Build forms in GPUI with typed values, a schema of rules, and the Field component. What React Hook Form and Zod give React.";

export const metadata: Metadata = pageMetadata({ title: "Form", description, path: "/docs/forms/form" });

const demo = formItem.example ?? "";
const arrayCode = formItem.examples?.find((example) => example.name === "array")?.code ?? "";

const reValidateModes: [string, string][] = [
  ["ReValidateMode::OnChange", "Revalidates on every change after a submit (default)."],
  ["ReValidateMode::OnBlur", "Revalidates when a field loses focus after a submit."],
  ["ReValidateMode::OnSubmit", "Waits for the next submit."],
];

const formState: [string, string][] = [
  ["is_dirty()", "The values differ from the defaults."],
  ["dirty_fields()", "Names of the fields changed away from their defaults."],
  ["touched_fields()", "Names of the fields that have lost focus."],
  ["is_valid()", "The values pass the schema and every async check that has run."],
  ["is_validating()", "An async check is running."],
  ["is_submitting()", "A submit is waiting for async checks or running its action."],
  ["is_submitted()", "The form was submitted since it was created or reset, valid or not."],
  ["is_submit_successful()", "The last submit passed and its action succeeded."],
  ["submit_count()", "Submits since the form was created or reset."],
  ["is_loading()", "load_values is still waiting for values."],
  ["default_values()", "The values reset returns to."],
];

const focusCode = `// Text inputs bound with form.input(...) already have one.
let plan = form.focus_handle(&field!(plan), window, cx);
let addons: Vec<_> = (0..ADDONS.len())
    .map(|ix| form.focus_handle_at(&field!(addons), ix, window, cx))
    .collect();
let f = form.read(cx);

RadioGroup::new("plan", selected).focus_handle(plan)
Checkbox::new(("addon", ix), checked).focus_handle(addons[ix].clone())

// A control on an array row: keyed by the row, so the handle moves with it.
let role = form.item_focus_handle(key, &field!(members[ix].role), window, cx);

// A control that owns its handle, like InputOtp, registers it.
form.register_focus(&field!(code), otp.focus_handle(cx), window, cx);

// Later, from any handler:
form.set_focus("plan", window, cx);`;

const tabCode = `// At your window's root view, once. GPUI leaves Tab to the app.
div()
    .track_focus(&self.focus_handle)
    .on_key_down(|event: &KeyDownEvent, window, cx| {
        if event.keystroke.key == "tab" {
            if event.keystroke.modifiers.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            cx.stop_propagation();
        }
    })`;

const watchCode = `// While rendering: read the value; the view re-renders when the form changes.
let plan = form.read(cx).get_value(&field!(plan));

// Anywhere else: subscribe. Keep the subscription for as long as you want the calls.
let subscription = form.watch(field!(plan), cx, |plan: &String, cx| {
    // Recalculate a price, enable a section...
});
let all = form.watch_all(cx, |values, changed, cx| { /* changed: Option<&SharedString> */ });`;

const triggerCode = `let validation = form.update(cx, |form, cx| {
    form.trigger("username", cx);              // one field
    form.trigger(["email", "password"], cx);   // several
    form.trigger(Names::All, cx)               // everything
});
validation.now() // Some(passed), or None while async checks run

// The result is a future, so you can await async checks too:
cx.spawn(async move |_| {
    if validation.await {
        // all passed
    }
})`;

const asyncCode = `async fn username_available(username: String, cx: AsyncApp) -> Result<(), SharedString> {
    cx.background_executor().timer(Duration::from_millis(800)).await;
    if TAKEN.contains(&username.as_str()) {
        Err(format!("\"{username}\" is already taken.").into())
    } else {
        Ok(())
    }
}

Schema::<SignUp>::new()
    .field(field!(username), string().min(3, "Username must be at least 3 characters."))
    .field_async(field!(username), username_available)
    // Across fields, reported on one path:
    .refine_async("email", |values: SignUp, cx| async move { check_invite(values, cx).await })`;

const criteriaCode = `Form::new(SignUp::default())
    .schema(sign_up_schema())
    .criteria_mode(CriteriaMode::All)

// f.field(name) lists every message; read them yourself with:
f.error_messages("password") // ["At least 8 characters.", "At least one number."]`;

const setValueCode = `form.update(cx, |form, cx| {
    // As if the user picked it: dirty, validated as the mode says.
    form.set_value(&field!(plan), "pro".to_string(), window, cx);

    // From code, like setValue(name, value, options): only the value changes unless you ask.
    form.set_value_with(
        &field!(plan),
        "pro".to_string(),
        SetValueOptions { should_validate: true, should_dirty: true, should_touch: false },
        window,
        cx,
    );
});`;

const resetCode = `form.update(cx, |form, cx| {
    form.reset(window, cx);

    // New values that also become the defaults, keeping what the options say.
    form.reset_with(Some(loaded), ResetOptions { keep_errors: true, ..Default::default() }, window, cx);

    // Fresh server values for every field the user hasn't changed, like keepDirtyValues.
    form.reset_with(Some(fresh), ResetOptions { keep_dirty_values: true, ..Default::default() }, window, cx);

    // One field, optionally with a new default.
    form.reset_field(&field!(email), ResetFieldOptions::default(), window, cx);

    // Errors only: one field, several, or all.
    form.clear_errors_of(["email", "password"], cx);
});`;

const valuesCode = `// Values from outside the form, such as a query result: replaces values and defaults.
form.set_values(profile, window, cx);

// Async defaults: is_loading() is true until the future resolves.
form.load_values(|cx| async move { fetch_profile(cx).await }, window, cx);`;

const disabledCode = `Form::new(values).disabled(true)        // the whole form
Form::new(values).disable_field("email") // one field: not validated, changes ignored

form.set_disabled(true, cx);
Button::new("save", "Save").disabled(f.is_disabled()).on_click(form.handle_submit())
Select::new("plan", value, open).disabled(f.field_disabled("plan"))`;

const submitCode = `Button::new("save", "Save").on_click(form.handle_submit_with(
    |values, window, cx| { /* valid: after any action succeeds */ },
    |errors, window, cx| { /* invalid: every error, in field order */ },
))`;

const modes: [string, string][] = [
  ["Mode::OnSubmit", "Validation triggers on submit (default)."],
  ["Mode::OnBlur", "Validation triggers on blur."],
  ["Mode::OnChange", "Validation triggers on every change."],
  ["Mode::OnTouched", "Validation triggers on first blur, then on every change."],
  ["Mode::All", "Validation triggers on blur and change."],
];

const anatomy = `let title = form.input(field!(title), window, cx, |input| {
    input.placeholder("Login button not working on mobile")
});
let f = form.read(cx);

f.field("title")
    .label("Bug Title")
    .description("Provide a concise title for your bug report.")
    .child(title)`;

const errors = `// A text field: the bound input turns red on its own.
f.field("email").label("Email").child(email)

// Other controls take the invalid state from the form.
Select::new("language", value, open).invalid(f.invalid("language"))
Checkbox::new("terms", f.values().terms).invalid(f.invalid("terms"))

// A message without a label, under a group of controls.
.when_some(f.error("tasks"), |set, error| set.child(Field::new().error(error)))`;

export default function FormPage() {
  return (
    <DocsPage href="/docs/forms/form" title="Form" description={description}>
      <P>
        This page builds a bug report form: a text input and a textarea. On submit the values are validated
        against a schema and any errors show next to their fields. The form is plain Rust that you copy into your
        app, so every rule, message and behavior is yours to change.
      </P>

      <H2>Demo</H2>
      <FormDemo />

      <H2>Installation</H2>
      <InlineCommand command="cargo hyuskui add form" />
      <P>
        Copies <Code>src/ui/form.rs</Code> with the <Code>field</Code> and <Code>input</Code> components it binds
        to. The demos also use <Code>card</Code>, <Code>button</Code> and <Code>toast</Code>; add them the same way.
      </P>

      <H2>Approach</H2>
      <P>
        Your own struct holds the values. A <Code>Schema</Code> says what is valid, with each rule carrying its
        message, like a Zod schema. A <Code>Form</Code> entity tracks errors, touched fields, the submit count and
        the pending action, like <Code>useForm</Code>. The <Code>Field</Code> component lays out the label, the
        control, the helper text and the error, and you keep full control of the layout.
      </P>
      <P>
        Text inputs are owned by the form and bound in one line. Checkboxes, switches, radio groups and selects
        stay controlled: they read from <Code>values()</Code> and report back through a handler the form gives you.
        Each takes a focus handle from the form too, so the form can focus any of them.
      </P>

      <H2>Anatomy</H2>
      <CodeBlock code={anatomy} />

      <H2>Form</H2>
      <H3>Create a schema</H3>
      <P>
        Describe the values with a struct, then the rules for each field. <Code>field!(title)</Code> names a field
        of the struct; errors are keyed by that name. Write <Code>Schema::&lt;BugReport&gt;::new()</Code> with the
        type spelled out: <Code>field!</Code> reads the field through a closure, and Rust needs to know the struct
        before it can check that the field exists.
      </P>
      <CodeBlock code={excerpt(demo, "#[derive", "pub fn form_demo")} />

      <H3>Set up the form</H3>
      <P>
        Create the form once, with its default values and schema, and say what happens after a valid submit. Then
        create its inputs; the form keeps them in sync with the values.
      </P>
      <CodeBlock code={excerpt(demo, "let form = window.use_keyed_state", "let f = form.read(cx);")} />

      <H3>Build the form</H3>
      <P>
        Read the form, and put each control in <Code>f.field(name)</Code>, which shows that field&apos;s error and
        turns its label red. Give the buttons <Code>form.handle_submit()</Code> and{" "}
        <Code>form.handle_reset()</Code>. The full source is under the demo above.
      </P>
      <CodeBlock code={excerpt(demo, "let f = form.read(cx);", ".child(Toaster::new())")} />

      <H3>Done</H3>
      <P>
        Submitting runs the schema. If anything fails, the errors appear under their fields and the first invalid
        field takes focus. If everything passes, <Code>on_success</Code> receives the values, and an async
        action runs first if you gave one (see <a href="/docs/forms/actions" className="font-medium underline underline-offset-4">Actions</a>).
      </P>

      <H2>Validation</H2>
      <H3>Client-side Validation</H3>
      <P>
        Rules start from <Code>string()</Code>, <Code>number()</Code>, <Code>array()</Code>, <Code>boolean()</Code>{" "}
        or <Code>optional()</Code>, with helpers such as <Code>min</Code>, <Code>max</Code>, <Code>email</Code> and{" "}
        <Code>required</Code>. Anything else is a closure: <Code>.refine(|name| ..., &quot;message&quot;)</Code>. Rules
        across fields, such as matching passwords, go on the schema:
      </P>
      <CodeBlock
        code={`Schema::<SignUp>::new()
    .field(field!(password), string().min(8, "Use at least 8 characters."))
    .refine("confirm", |values| values.confirm == values.password, "Passwords don't match.")`}
      />

      <H3>Validation Modes</H3>
      <P>
        <Code>Form::mode</Code> sets when fields validate before the first submit. After a submit, every mode
        revalidates on change, so errors clear as soon as they are fixed.
      </P>
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b bg-muted/50 text-left">
              <th className="px-4 py-2.5 font-medium">Mode</th>
              <th className="px-4 py-2.5 font-medium">Description</th>
            </tr>
          </thead>
          <tbody>
            {modes.map(([mode, what]) => (
              <tr key={mode} className="border-b last:border-0">
                <td className="w-2/5 px-4 py-2.5 font-mono text-xs">{mode}</td>
                <td className="px-4 py-2.5 text-muted-foreground">{what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <CodeBlock code={`Form::new(Account::default()).schema(account_schema()).mode(Mode::OnTouched)`} />
      <FormExample name="modes" />

      <H3>Revalidation</H3>
      <P>
        <Code>re_validate_mode</Code> sets when fields validate again after a submit, like{" "}
        <Code>reValidateMode</Code>. <Code>delay_error(Duration)</Code> holds a new error back until the user
        stops typing for that long; fixing the field clears its error at once. As in react-hook-form, whose{" "}
        <Code>handleSubmit</Code> and <Code>trigger</Code> set errors directly, a submit or{" "}
        <Code>trigger</Code> shows every error straight away; the delay applies to validation from changes and
        blurs, before and after a submit.
      </P>
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <tbody>
            {reValidateModes.map(([mode, what]) => (
              <tr key={mode} className="border-b last:border-0">
                <td className="w-2/5 px-4 py-2.5 font-mono text-xs">{mode}</td>
                <td className="px-4 py-2.5 text-muted-foreground">{what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <CodeBlock
        code={`Form::new(Account::default())
    .mode(Mode::OnBlur)
    .re_validate_mode(ReValidateMode::OnBlur)
    .delay_error(Duration::from_millis(500))`}
      />

      <H3>Async Validation</H3>
      <P>
        <Code>field_async</Code> adds a check that runs off the main flow, such as asking a server whether a username
        is free. It runs once the field&apos;s other rules pass, and a newer run cancels the one before it, so a
        check that sleeps first also debounces typing. <Code>get_field_state(name).is_validating</Code> and{" "}
        <Code>is_validating()</Code> say when one is running, and a submit waits for them before running its
        action. <Code>refine_async</Code> checks across fields.
      </P>
      <P>
        Several async checks on one field run one at a time, in the order you added them, like react-hook-form&apos;s{" "}
        <Code>validate: {"{ a, b }"}</Code>: the first failure ends the run, or with <Code>CriteriaMode::All</Code>{" "}
        the rest still run after it and every message is kept. Order matters when a later check is the expensive
        one. Checks on different fields run at the same time.
      </P>
      <CodeBlock code={asyncCode} />
      <FormExample name="async_validation" />

      <H3>Criteria Mode</H3>
      <P>
        By default a field shows the first rule it fails. With <Code>CriteriaMode::All</Code> it keeps every failed
        rule&apos;s message, like <Code>criteriaMode: &quot;all&quot;</Code>, and <Code>f.field(name)</Code> lists
        them. The password in the demo above uses it.
      </P>
      <CodeBlock code={criteriaCode} />

      <H3>Validating on demand</H3>
      <P>
        <Code>trigger</Code> validates some fields now, whatever the mode, and shows their errors, like
        react-hook-form&apos;s <Code>trigger</Code>. It returns a <Code>Validation</Code>: read <Code>now()</Code>,
        or await it when async checks are involved. Use it for a multi-step form&apos;s Next button.
      </P>
      <CodeBlock code={triggerCode} />

      <H2>Displaying Errors</H2>
      <P>
        <Code>f.field(name)</Code> shows the field&apos;s error under the control and colors the label, like
        shadcn&apos;s <Code>data-invalid</Code>. A bound text input gets its red border from the form. For other
        controls, pass <Code>f.invalid(name)</Code> to their <Code>invalid</Code> method, the equivalent of{" "}
        <Code>aria-invalid</Code>.
      </P>
      <CodeBlock code={errors} />

      <H2>Keyboard and Focus</H2>
      <P>
        Every control is a tab stop with a focus ring for keyboard use. Space toggles a checkbox or switch; Enter,
        Space or the down arrow opens a select, combobox or date picker; the arrow keys move through a radio group and select as
        they go. A radio group or toggle group is one tab stop, like the platform&apos;s own.
      </P>
      <H3>Tab order</H3>
      <P>
        Tab and Shift-Tab follow the order fields are drawn in. GPUI leaves the Tab key to the app, like a keymap
        entry, so bind it once at your window&apos;s root:
      </P>
      <CodeBlock code={tabCode} />

      <H3>setFocus</H3>
      <P>
        <Code>set_focus(name)</Code> focuses a field&apos;s control, like <Code>setFocus</Code>. Text inputs from{" "}
        <Code>form.input</Code> are registered already. For other controls, get a handle from{" "}
        <Code>form.focus_handle</Code> (or <Code>focus_handle_at</Code> for several controls on one field, like a
        list of checkboxes) and pass it to the control&apos;s <Code>.focus_handle(...)</Code>. On an array row, use{" "}
        <Code>item_focus_handle(key, ...)</Code> so the handle stays with its row as rows move. A control that owns
        its handle, such as <Code>InputOtp</Code>, registers it with <Code>register_focus</Code>. The form also
        watches when focus leaves the field, so it counts as touched and validates in <Code>Mode::OnBlur</Code>.
        Focus inside a select&apos;s, combobox&apos;s or date picker&apos;s own list is still in the field, so opening
        one doesn&apos;t count; leaving the field does. Without a handle a control keeps its own, so it is still a
        tab stop.
      </P>
      <CodeBlock code={focusCode} />
      <P>
        A failed submit focuses the first invalid field in schema order, whatever control it is. Turn that off with{" "}
        <Code>should_focus_error(false)</Code>. In this demo the select comes first in the schema; submit it empty
        to see focus land there. The buttons focus each field. The field shows its focus ring even though you clicked,
        as a browser shows <Code>:focus-visible</Code> when a script moves focus, so the user sees where it went; the
        next pointer press ends it.
      </P>
      <FormExample name="set_focus" />

      <H2>Working with Different Field Types</H2>
      <H3>Input</H3>
      <P>
        <Code>form.input(field!(name), window, cx, build)</Code> creates the input the first time, binds it, and
        returns it every render after. Enter submits the form.
      </P>
      <FormExample name="input" />

      <H3>Textarea</H3>
      <P>A multi-line input binds the same way. Enter adds a new line.</P>
      <FormExample name="textarea" />

      <H3>Select</H3>
      <P>
        Pass the current value from <Code>values()</Code> and turn the chosen option into the field&apos;s value with{" "}
        <Code>form.on_change_with</Code>.
      </P>
      <FormExample name="select" />

      <H3>Checkbox</H3>
      <P>
        A group of checkboxes edits one <Code>Vec</Code>: each box adds or removes its id, and{" "}
        <Code>array().min(1, ...)</Code> requires one.
      </P>
      <FormExample name="checkbox" />

      <H3>Radio Group</H3>
      <P>The radio group reports an index; map it to the value you store.</P>
      <FormExample name="radio_group" />

      <H3>Switch</H3>
      <P>
        <Code>form.on_change(field!(two_factor))</Code> hands the switch&apos;s new value straight to a{" "}
        <Code>bool</Code> field.
      </P>
      <FormExample name="switch" />

      <H3>Complex Forms</H3>
      <P>Radio cards, a select, a checkbox list and a switch, all in one schema.</P>
      <FormExample name="complex" />

      <H2>Watching Values</H2>
      <P>
        A view that reads the form re-renders when it changes, so reading a value while rendering is{" "}
        <Code>watch(name)</Code>. To react elsewhere, subscribe: <Code>form.watch</Code> calls back with one
        field&apos;s new value, <Code>form.watch_all</Code> with every value and the name that changed.
        react-hook-form calls back inside <Code>setValue</Code>; GPUI delivers the call when the form&apos;s update
        returns. That is still before the next frame draws, so whatever the callback changes shows in the same
        frame, but code later in the same <Code>form.update</Code> doesn&apos;t see it yet.
      </P>
      <CodeBlock code={watchCode} />

      <H2>Form State</H2>
      <P>
        The form answers what <Code>formState</Code> does. <Code>get_field_state(name)</Code> returns one
        field&apos;s <Code>invalid</Code>, <Code>is_dirty</Code>, <Code>is_touched</Code>,{" "}
        <Code>is_validating</Code> and <Code>error</Code>.
      </P>
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <tbody>
            {formState.map(([name, what]) => (
              <tr key={name} className="border-b last:border-0">
                <td className="w-2/5 px-4 py-2.5 font-mono text-xs">{name}</td>
                <td className="px-4 py-2.5 text-muted-foreground">{what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <FormExample name="state" />

      <H2>Setting Values</H2>
      <P>
        Control handlers call <Code>set_value</Code>, which acts like the user: the field turns dirty and validates
        as the mode says. From code, <Code>set_value_with</Code> takes <Code>SetValueOptions</Code> like{" "}
        <Code>setValue</Code>&apos;s options.
      </P>
      <CodeBlock code={setValueCode} />

      <H3>Values from outside</H3>
      <P>
        Like the <Code>values</Code> prop, <Code>set_values</Code> takes values loaded elsewhere and makes them the
        defaults too, so the form isn&apos;t dirty. <Code>load_values</Code> is async <Code>defaultValues</Code>; the
        Load profile button above uses it.
      </P>
      <CodeBlock code={valuesCode} />

      <H2>Submitting</H2>
      <P>
        <Code>handle_submit</Code> uses the form&apos;s <Code>on_success</Code> and <Code>on_invalid</Code>.{" "}
        <Code>handle_submit_with</Code> takes both handlers for one button, like{" "}
        <Code>handleSubmit(onValid, onInvalid)</Code>. Pressing the button with the pointer takes focus off the
        field being edited, so that field turns touched, as its blur does in a browser; submitting with Enter from
        a text input leaves it untouched. For server actions, see{" "}
        <a href="/docs/forms/actions" className="font-medium underline underline-offset-4">Actions</a>.
      </P>
      <CodeBlock code={submitCode} />

      <H3>Disabled</H3>
      <P>
        A disabled form disables its bound inputs and takes them out of the Tab order, its handlers ignore changes,
        and submit and reset do nothing. Controls the form doesn&apos;t own, and your buttons, show it when you pass{" "}
        <Code>f.is_disabled()</Code> or <Code>f.field_disabled(name)</Code> to their <Code>disabled</Code>. A
        disabled field isn&apos;t validated.
      </P>
      <CodeBlock code={disabledCode} />

      <H2>Resetting the Form</H2>
      <P>
        <Code>reset</Code> returns to the default values and clears errors, touched and dirty fields and the submit
        count. Bound inputs update their text, and a pending submit is abandoned. <Code>reset_with</Code> takes new
        values and <Code>ResetOptions</Code> (<Code>keep_errors</Code>, <Code>keep_dirty</Code>,{" "}
        <Code>keep_values</Code>, <Code>keep_defaults</Code>, <Code>keep_submit_count</Code>,{" "}
        <Code>keep_touched</Code>, <Code>keep_dirty_values</Code>); <Code>reset_field</Code> resets one field.{" "}
        <Code>keep_dirty_values</Code> takes the new values only for fields the user hasn&apos;t changed and keeps
        the rest, with their dirty state, like <Code>keepDirtyValues</Code>. A changed field on an array row whose
        rows have since moved keeps its whole array.
      </P>
      <CodeBlock code={resetCode} />

      <H2>Array Fields</H2>
      <P>
        A <Code>Vec</Code> field holds a list of items the user can add to and remove from, like{" "}
        <Code>useFieldArray</Code>.
      </P>
      <FormExample name="array" />

      <H3>Stable keys</H3>
      <P>
        <Code>keys</Code> returns one key per item that stays with the item when others are removed or moved.
        Create each row&apos;s input with <Code>form.item_input(key, ...)</Code> so the row keeps its input and
        focus.
      </P>
      <CodeBlock code={excerpt(arrayCode, "let keys = form.read(cx)", "let rows: Vec<_>")} />

      <H3>Adding, moving and removing items</H3>
      <P>
        <Code>append</Code>, <Code>prepend</Code> and <Code>insert</Code> add items; <Code>remove</Code> drops one
        with its input and errors; <Code>swap</Code> and <Code>move_item</Code> reorder; <Code>update</Code>{" "}
        replaces one item and <Code>replace</Code> all of them. Errors, touched and dirty state, inputs and focus
        stay with their rows, including errors from the server. In the demo, submit with a bad address, then move
        its row up or insert one above it.
      </P>

      <H3>Other controls on rows</H3>
      <P>
        A select, checkbox or other control on a row takes its handle from{" "}
        <Code>form.item_focus_handle(key, &amp;field!(members[ix].role), ...)</Code>. The handle stays with the row,
        so <Code>set_focus(&quot;members.1.role&quot;)</Code> and a failed submit reach it wherever the row has
        moved. Save the demo below to see focus land on the second row&apos;s select.
      </P>
      <FormExample name="array_controls" />

      <H3>Array Validation</H3>
      <P>
        Rules on the array check its length. <Code>each</Code> checks a field of every item, and its errors land on
        paths like <Code>emails.1.address</Code>.
      </P>
      <CodeBlock code={excerpt(arrayCode, "fn contact_schema", "pub fn form_array")} />
    </DocsPage>
  );
}
