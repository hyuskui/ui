import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { registry } from "@/__registry__";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { ComponentPreview } from "@/components/component-preview";
import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
import { GpuiPreview } from "@/components/gpui-preview";
import { InstallTabs } from "@/components/install-tabs";
import { PlatformTabs } from "@/components/platform-tabs";
import { pageMetadata } from "@/lib/metadata";
import { componentHref, componentSlug } from "@/lib/registry-types";

const components = registry.filter((item) => item.type === "registry:ui");

export function generateStaticParams() {
  return components.map((item) => ({ slug: componentSlug(item.name) }));
}

export async function generateMetadata({ params }: PageProps<"/docs/components/[slug]">): Promise<Metadata> {
  const { slug } = await params;
  const item = components.find((c) => componentSlug(c.name) === slug);
  return item
    ? pageMetadata({ title: item.title, description: item.description, path: componentHref(item.name) })
    : {};
}

export default async function ComponentPage({ params }: PageProps<"/docs/components/[slug]">) {
  const { slug } = await params;
  const item = components.find((c) => componentSlug(c.name) === slug);
  if (!item) notFound();

  const source = item.files[0];
  const example = item.example ?? "";

  return (
    <DocsPage href={componentHref(item.name)} title={item.title} description={item.description}>
      <PlatformTabs active="web" />
      <ComponentPreview preview={<GpuiPreview name={item.name} />} code={<CodeBlock code={example} className="rounded-none border-0" />} />

      <H2>Installation</H2>
      <InstallTabs
        command={
          <>
            <InlineCommand command={`cargo hyuskui add ${componentSlug(item.name)}`} />
            <P>
              Copies <Code>src/ui/{item.name}.rs</Code> into your project, along with any components it depends on, and
              registers the module in <Code>src/ui/mod.rs</Code>.
            </P>
          </>
        }
        manual={
          <Steps>
            <Step title="Install the theme">
              <P>
                Every component reads colors from <Code>crate::theme</Code>. Follow the{" "}
                <a href="/docs/installation" className="font-medium underline underline-offset-4">installation guide</a>{" "}
                if you have not added it yet.
              </P>
            </Step>
            <Step title="Copy the source">
              <P>
                Paste the code below into <Code>src/ui/{item.name}.rs</Code>.
              </P>
              <CodeBlock code={source.content} title={`src/ui/${item.name}.rs`} />
            </Step>
            <Step title="Register the module">
              <CodeBlock code={`// src/ui/mod.rs\npub mod ${item.name};`} />
            </Step>
          </Steps>
        }
      />

      <H2>Usage</H2>
      <CodeBlock code={`use crate::ui::${item.name}::*;`} />
    </DocsPage>
  );
}
