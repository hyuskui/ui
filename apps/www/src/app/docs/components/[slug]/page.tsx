import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { registry } from "@/__registry__";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { ComponentPreview } from "@/components/component-preview";
import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
import { Demo } from "@/components/previews/demos";

const components = registry.filter((item) => item.type === "registry:ui");

export function generateStaticParams() {
  return components.map((item) => ({ slug: item.name }));
}

export async function generateMetadata({ params }: PageProps<"/docs/components/[slug]">): Promise<Metadata> {
  const { slug } = await params;
  const item = components.find((c) => c.name === slug);
  return item ? { title: item.title, description: item.description } : {};
}

export default async function ComponentPage({ params }: PageProps<"/docs/components/[slug]">) {
  const { slug } = await params;
  const item = components.find((c) => c.name === slug);
  if (!item) notFound();

  const source = item.files[0];
  const example = item.example ?? "";

  return (
    <DocsPage href={`/docs/components/${item.name}`} title={item.title} description={item.description}>
      <ComponentPreview preview={<Demo name={item.name} />} code={<CodeBlock code={example} title={`examples/${item.name}_demo.rs`} />} />

      <H2>Installation</H2>
      <Steps>
        <Step title="Add the component">
          <InlineCommand command={`cargo hyuskui add ${item.name}`} />
          <P>
            Or copy it by hand: paste the source below into <Code>src/ui/{item.name}.rs</Code> and register it in{" "}
            <Code>src/ui/mod.rs</Code>.
          </P>
        </Step>
        <Step title="Make sure the theme is installed">
          <P>
            Every component reads colors from <Code>crate::theme</Code>. If you have not run <Code>cargo hyuskui init</Code>,
            follow the <a href="/docs/installation" className="font-medium underline underline-offset-4">installation guide</a>{" "}
            first.
          </P>
        </Step>
      </Steps>

      <H2>Usage</H2>
      <CodeBlock code={`use crate::ui::${item.name}::*;`} />

      <H2>Source</H2>
      <P>This file is yours after install. Change the styles, add variants, or delete what you do not need.</P>
      <CodeBlock code={source.content} title={`src/ui/${item.name}.rs`} />
    </DocsPage>
  );
}
