import type { Metadata } from "next";
import Link from "next/link";

import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";
import { FormDemo } from "@/components/form-example";
import { pageMetadata } from "@/lib/metadata";

const description =
  "Form state, validation and async actions for GPUI, in one Rust file you own. What React Hook Form, Zod and server actions give React apps.";

export const metadata: Metadata = pageMetadata({ title: "Forms", description, path: "/docs/forms" });

const pieces: [string, string][] = [
  ["Schema", "The rules for your values struct, each with its message, like a Zod schema."],
  ["Form", "An entity holding the values, errors, touched fields, submit count and pending action, like useForm."],
  ["Field", "The existing component that lays out a label, the control, helper text and the error."],
  ["Actions", "An async function that runs after validation, like a server action, with pending state and server errors."],
];

const outline = `#[derive(Clone, Default, Debug, PartialEq)]
struct SignUp { email: String }

let form = cx.new(|_| {
    Form::new(SignUp::default())
        .schema(Schema::<SignUp>::new().field(field!(email), string().email("Enter a valid email address.")))
        .action(|values, cx| async move { /* call your backend */ Ok(()) })
        .on_success(|values, _, cx| toast(Toast::new("Welcome aboard"), cx))
});`;

export default function FormsPage() {
  return (
    <DocsPage href="/docs/forms" title="Forms" description={description}>
      <P>
        Forms are hard to get right from scratch: validation timing, error display, focus, resets, lists of fields,
        and a submit that waits on the network without being sent twice. hyuskui ships all of it as{" "}
        <Code>src/ui/form.rs</Code>, plain Rust you copy into your app and change as you like. There is no form
        crate to depend on, and the demos below are the real code running in GPUI.
      </P>
      <FormDemo />
      <InlineCommand command="cargo hyuskui add form" />

      <H2>How it fits together</H2>
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <tbody>
            {pieces.map(([name, what]) => (
              <tr key={name} className="border-b last:border-0">
                <td className="w-1/4 px-4 py-2.5 font-mono text-xs">{name}</td>
                <td className="px-4 py-2.5 text-muted-foreground">{what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <CodeBlock code={outline} />
      <P>
        Beyond what React Hook Form does out of the box, a failed submit focuses the first invalid field, and an
        action&apos;s errors can land on a field or on the whole form.
      </P>

      <H2>Guides</H2>
      <div className="grid gap-4 sm:grid-cols-2">
        <GuideLink href="/docs/forms/form" title="Form">
          Schemas, validation modes, errors, every control type, resetting and array fields.
        </GuideLink>
        <GuideLink href="/docs/forms/actions" title="Actions">
          Async submits with pending state, server errors and double-submit protection.
        </GuideLink>
      </div>
    </DocsPage>
  );
}

function GuideLink({ href, title, children }: { href: string; title: string; children: React.ReactNode }) {
  return (
    <Link href={href} className="flex flex-col gap-1 rounded-xl border p-4 transition-colors hover:bg-accent">
      <span className="font-medium">{title}</span>
      <span className="text-sm text-muted-foreground">{children}</span>
    </Link>
  );
}
