import type { Metadata } from "next";

import { CodeBlock } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";
import { excerpt, FormExample, formItem } from "@/components/form-example";
import { pageMetadata } from "@/lib/metadata";

const description =
  "Run an async action after a valid submit, like React's server actions and useActionState: pending state, server errors and no double submits.";

export const metadata: Metadata = pageMetadata({ title: "Actions", description, path: "/docs/forms/actions" });

const actions = formItem.examples?.find((example) => example.name === "actions")?.code ?? "";

const states: [string, string][] = [
  ["SubmitState::Idle", "Not submitted since the form was created or reset."],
  ["SubmitState::Pending", "The action is running. Further submits are ignored."],
  ["SubmitState::Succeeded", "Valid, and the action returned Ok. on_success has run."],
  ["SubmitState::Failed", "Invalid, or the action returned ServerErrors."],
];

export default function ActionsPage() {
  return (
    <DocsPage href="/docs/forms/actions" title="Actions" description={description}>
      <P>
        An action is an async function that receives the validated values, the way a server action does. It runs
        on GPUI&apos;s foreground executor, so it works the same on desktop and in the single-threaded web build.
        Try the name <Code>acme</Code> for a field error, or the EU West region for a form error.
      </P>
      <FormExample name="actions" />

      <H2>Writing an action</H2>
      <P>
        Give the form an <Code>async fn</Code> (or a closure returning a future) that takes the values and an{" "}
        <Code>AsyncApp</Code>. Return <Code>Ok(())</Code> on success; <Code>on_success</Code> then runs with the
        values, which is the place for a toast or navigation.
      </P>
      <CodeBlock code={excerpt(actions, "/// Stands in for a request", "pub fn form_actions")} />
      <CodeBlock code={excerpt(actions, "let form = window.use_keyed_state", "let region_open")} />

      <H2>Pending state</H2>
      <P>
        While the action runs, <Code>is_pending()</Code> is true. Disable the submit button and show a{" "}
        <Code>Spinner</Code> in it:
      </P>
      <CodeBlock code={excerpt(actions, "Button::new(\"form-actions-submit\"", ".on_click(form.handle_submit())")} />
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <tbody>
            {states.map(([state, what]) => (
              <tr key={state} className="border-b last:border-0">
                <td className="w-2/5 px-4 py-2.5 font-mono text-xs">{state}</td>
                <td className="px-4 py-2.5 text-muted-foreground">{what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <H2>Server errors</H2>
      <P>
        Return <Code>ServerErrors</Code> to report what the server rejected. <Code>.field(name, message)</Code>{" "}
        shows an error on a field, focuses it, and clears once the user edits that field.{" "}
        <Code>.form(message)</Code> is about the submission as a whole; read it back with <Code>form_error()</Code>,
        for example in an <Code>Alert</Code>. The next submit clears it.
      </P>
      <CodeBlock
        code={`Err(ServerErrors::new().field("name", "That name is taken."))
Err(ServerErrors::new().form("EU West is at capacity right now. Pick another region."))`}
      />

      <H2>Preventing double submit</H2>
      <P>
        <Code>submit</Code> returns early while an action is pending, so a second click, or Enter in a field, can&apos;t
        send the request twice, even if you forget to disable the button. <Code>reset</Code> drops the running
        action, which cancels it.
      </P>
    </DocsPage>
  );
}
