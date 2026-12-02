import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { registry } from "@/__registry__";
import { aiElements } from "@/__registry__/ai";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { ComponentPreview } from "@/components/component-preview";
import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
import { GpuiPreview } from "@/components/gpui-preview";
import { StarNote } from "@/components/star-note";
import { aiElementHref } from "@/lib/ai-elements";
import { pageMetadata } from "@/lib/metadata";
import { componentHref, componentSlug } from "@/lib/registry-types";

export function generateStaticParams() {
  return aiElements.map((element) => ({ slug: element.slug }));
}

export async function generateMetadata({ params }: PageProps<"/docs/ai-elements/[slug]">): Promise<Metadata> {
  const { slug } = await params;
  const element = aiElements.find((e) => e.slug === slug);
  return element
    ? pageMetadata({ title: element.title, description: element.description, path: aiElementHref(element.slug) })
    : {};
}

export default async function AiElementPage({ params }: PageProps<"/docs/ai-elements/[slug]">) {
  const { slug } = await params;
  const element = aiElements.find((e) => e.slug === slug);
  if (!element) notFound();

  const components = element.uses
    .map((name) => registry.find((item) => item.name === name))
    .filter((item) => item !== undefined);
  const command = `cargo hyuskui add ${[...components.map((item) => componentSlug(item.name)), ...(element.icons ? ["icons"] : [])].join(" ")}`;
  const file = `src/ai/${element.name}.rs`;

  return (
    <DocsPage href={aiElementHref(element.slug)} title={element.title} description={element.description}>
      <ComponentPreview
        preview={<GpuiPreview name={`ai/${element.name}`} height={element.height} />}
        code={<CodeBlock code={element.code} className="rounded-none border-0" />}
      />

      <H2>Installation</H2>
      <Steps>
        <Step title="Add the components">
          <InlineCommand command={command} />
          {components.length > 0 && (
            <P>
              Uses{" "}
              {components.map((item, ix) => (
                <span key={item.name}>
                  {ix > 0 && (ix === components.length - 1 ? " and " : ", ")}
                  <Link href={componentHref(item.name)} className="font-medium underline underline-offset-4">
                    {item.title}
                  </Link>
                </span>
              ))}
              .
            </P>
          )}
          <StarNote />
        </Step>
        <Step title="Copy the pattern">
          <P>
            Paste the code into <Code>{file}</Code> and declare the module. The demo plays scripted data on a timer;
            drive it from your agent&apos;s events instead.
          </P>
          <CodeBlock code={element.code} title={file} />
        </Step>
      </Steps>
    </DocsPage>
  );
}
