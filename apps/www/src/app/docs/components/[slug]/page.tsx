import { cargoAdd } from "@/lib/crypto-elements";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { registry } from "@/__registry__";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { ComponentPreview } from "@/components/component-preview";
import { Code, DocsPage, H2, H3, P, Step, Steps } from "@/components/docs-page";
import { GpuiPreview } from "@/components/gpui-preview";
import { InstallTabs } from "@/components/install-tabs";
import { PlatformTabs } from "@/components/platform-tabs";
import { pageMetadata } from "@/lib/metadata";
import { type ApiType, componentHref, componentSlug } from "@/lib/registry-types";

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

/** Turns `code` spans in a doc sentence into <Code>. */
function renderInlineCode(text: string) {
  return text.split(/(`[^`]+`)/).map((part, ix) =>
    part.startsWith("`") && part.endsWith("`") ? <Code key={ix}>{part.slice(1, -1)}</Code> : part,
  );
}

/** `size(mut self, size: impl Into<AvatarSize>) -> Self` reads as `.size(size: impl Into<AvatarSize>)`. */
function methodLabel(typeName: string, signature: string) {
  const builder = signature.match(/^(\w+)\(mut self(?:, )?(.*)\) -> Self$/);
  if (builder) return `.${builder[1]}(${builder[2]})`;
  const method = signature.match(/^(\w+)\(&(?:mut )?self(?:, )?(.*)\)(.*)$/);
  if (method) return `.${method[1]}(${method[2]})${method[3]}`;
  return `${typeName}::${signature}`;
}

function ApiTable({ type }: { type: ApiType }) {
  const rows =
    type.kind === "enum"
      ? type.variants.map((v) => ({ key: v.name, label: `${type.name}::${v.name}`, description: v.description }))
      : type.methods.map((m) => ({ key: m.name, label: methodLabel(type.name, m.signature), description: m.description }));
  return (
    <div className="divide-y rounded-lg border text-sm">
      <div className="bg-muted/50 px-4 py-2.5 font-medium">{type.kind === "enum" ? "Variant" : "Method"}</div>
      {rows.map((row) => (
        <div key={row.key} className="flex flex-col gap-1 px-4 py-3">
          <code className="font-mono text-xs break-words">{row.label}</code>
          {row.description && <p className="text-muted-foreground">{renderInlineCode(row.description)}</p>}
        </div>
      ))}
    </div>
  );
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
      <ComponentPreview preview={<GpuiPreview name={item.name} height={item.height} />} code={<CodeBlock code={example} className="rounded-none border-0" />} />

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

      {item.api && item.api.length > 0 && (
        <>
          <H2>API Reference</H2>
          {item.api.map((type) => (
            <section key={type.name} className="flex flex-col gap-3">
              <H3>{type.name}</H3>
              {type.description && <P>{renderInlineCode(type.description)}</P>}
              <ApiTable type={type} />
            </section>
          ))}
        </>
      )}
    </DocsPage>
  );
}
