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
        text field takes focus. If everything passes, <Code>on_success</Code> receives the values, and an async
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

      <H2>Displaying Errors</H2>
      <P>
        <Code>f.field(name)</Code> shows the field&apos;s error under the control and colors the label, like
        shadcn&apos;s <Code>data-invalid</Code>. A bound text input gets its red border from the form. For other
        controls, pass <Code>f.invalid(name)</Code> to their <Code>invalid</Code> method, the equivalent of{" "}
        <Code>aria-invalid</Code>.
      </P>
      <CodeBlock code={errors} />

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

      <H2>Resetting the Form</H2>
      <P>
        <Code>reset</Code> returns to the default values and clears errors, touched fields and the submit count.
        Bound inputs update their text, and a pending action is abandoned.
      </P>
      <CodeBlock
        code={`Button::new("reset", "Reset")
    .variant(ButtonVariant::Outline)
    .on_click(form.handle_reset())`}
      />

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

      <H3>Adding and removing items</H3>
      <P>
        <Code>append</Code> adds an item at the end, <Code>remove</Code> drops one with its input and errors, and{" "}
        <Code>move_item</Code> reorders. The add button is disabled at five items and the remove buttons only show
        when there is more than one.
      </P>

      <H3>Array Validation</H3>
      <P>
        Rules on the array check its length. <Code>each</Code> checks a field of every item, and its errors land on
        paths like <Code>emails.1.address</Code>.
      </P>
      <CodeBlock code={excerpt(arrayCode, "fn contact_schema", "pub fn form_array")} />
    </DocsPage>
  );
}
