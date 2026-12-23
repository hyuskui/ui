import { cargoAdd } from "@/lib/crypto-elements";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { registry } from "@/__registry__";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { ComponentPreview } from "@/components/component-preview";
import { Code, DocsPage, H2, H3, P, Step, Steps } from "@/components/docs-page";
import { ApiReference, renderInlineCode } from "@/components/api-reference";
import { GpuiPreview } from "@/components/gpui-preview";
import { InstallTabs } from "@/components/install-tabs";
import { PlatformTabs } from "@/components/platform-tabs";
import { StarNote } from "@/components/star-note";
import { StoreSetup } from "@/components/store-setup";
import { pageMetadata } from "@/lib/metadata";
import { componentHref, componentSlug, isComponentPage } from "@/lib/registry-types";

const components = registry.filter(isComponentPage);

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
      <PlatformTabs />
      {/* Payment stores have nothing to look at; their pages show setup instead. */}
      {example && (
        <ComponentPreview preview={<GpuiPreview name={item.name} height={item.height} />} code={<CodeBlock code={example} className="rounded-none border-0" />} />
      )}

      <H2>Installation</H2>
      <InstallTabs
        command={
          <>
            <InlineCommand command={`cargo hyuskui add ${componentSlug(item.name)}`} />
            <P>
              Copies <Code>src/ui/{item.name}.rs</Code> into your project, along with any components it depends on, and
              registers the module in <Code>src/ui/mod.rs</Code>.
            </P>
            {item.crates && item.crates.length > 0 && (
              <P>
                It also runs <Code>{cargoAdd(item.crates)}</Code> for the crates this component uses,
                unless your <Code>Cargo.toml</Code> already lists them.
              </P>
            )}
            <StarNote />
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
            {item.dependencies.includes("icons") && (
              <Step title="Install the icons">
                <P>
                  This component draws icons from <Code>crate::icons</Code>. Copy{" "}
                  <a href="/docs/icons" className="font-medium underline underline-offset-4">src/icons.rs</a> into your
                  project and declare <Code>mod icons;</Code> next to <Code>mod theme;</Code>.
                </P>
              </Step>
            )}
            {item.crates && item.crates.length > 0 && (
              <Step title="Add the crates">
                <InlineCommand command={cargoAdd(item.crates)} />
              </Step>
            )}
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

      <StoreSetup name={item.name} files={item.files} />

      {item.examples && item.examples.length > 0 && (
        <>
          <H2>Examples</H2>
          {item.examples.map((example) => (
            <section key={example.name} className="flex flex-col gap-3">
              <H3>{example.title}</H3>
              {example.description && <P>{renderInlineCode(example.description)}</P>}
              <ComponentPreview
                preview={<GpuiPreview name={`${item.name}/${example.name}`} height={example.height} />}
                code={<CodeBlock code={example.code} className="rounded-none border-0" />}
              />
            </section>
          ))}
        </>
      )}

      <ApiReference api={item.api} />
    </DocsPage>
  );
}
