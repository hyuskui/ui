import type { Metadata } from "next";
import Link from "next/link";

import { aiElements } from "@/__registry__/ai";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
import { aiElementHref } from "@/lib/ai-elements";
import { pageMetadata } from "@/lib/metadata";

const description =
  "Patterns for agentic interfaces, built from hyuskui components. Each is a GPUI view you copy into your project.";

export const metadata: Metadata = pageMetadata({ title: "AI Elements", description, path: "/docs/ai-elements" });

export default function AiElementsPage() {
  return (
    <DocsPage href="/docs/ai-elements" title="AI Elements" description={description}>
      <P>
        Chat threads, streaming reasoning, tool calls, plans, approvals and terminal output: the pieces an agent&apos;s
        interface is made of. There is no crate to depend on. A pattern is a single Rust file that composes
        components such as <Link href="/docs/components/trace" className="font-medium underline underline-offset-4">Trace</Link>,{" "}
        <Link href="/docs/components/message" className="font-medium underline underline-offset-4">Message</Link> and{" "}
        <Link href="/docs/components/code-block" className="font-medium underline underline-offset-4">Code Block</Link>, so you
        own every line and can wire it to your agent&apos;s events.
      </P>

      <H2>Patterns</H2>
      <div className="grid gap-3 sm:grid-cols-2">
        {aiElements.map((element) => (
          <Link
            key={element.slug}
            href={aiElementHref(element.slug)}
            className="flex flex-col gap-1 rounded-lg border p-4 transition-colors hover:bg-muted/50"
          >
            <span className="text-sm font-medium">{element.title}</span>
            <span className="line-clamp-2 text-sm text-muted-foreground">{element.description}</span>
          </Link>
        ))}
      </div>

      <H2>Installation</H2>
      <Steps>
        <Step title="Add the components">
          <P>Each pattern lists the components it uses. Most build on Trace and Code Block:</P>
          <InlineCommand command="cargo hyuskui add trace code-block" />
        </Step>
        <Step title="Copy a pattern">
          <P>
            Open a pattern, copy its code into your project, for example <Code>src/ai/tool.rs</Code>, and render the
            view like any other. The demos play back scripted data on a timer; replace that with your agent&apos;s
            stream and call <Code>cx.notify()</Code> as events arrive.
          </P>
          <CodeBlock code={`// src/main.rs\nmod ai {\n    pub mod tool;\n}`} />
        </Step>
      </Steps>
    </DocsPage>
  );
}
