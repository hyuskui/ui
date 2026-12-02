import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { registry } from "@/__registry__";
import { cryptoElements } from "@/__registry__/crypto";
import { ApiReference } from "@/components/api-reference";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { ComponentPreview } from "@/components/component-preview";
import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
import { GpuiPreview } from "@/components/gpui-preview";
import { cargoAdd, cryptoElementHref } from "@/lib/crypto-elements";
import { pageMetadata } from "@/lib/metadata";
import { componentHref, componentSlug } from "@/lib/registry-types";

export function generateStaticParams() {
  return cryptoElements.map((element) => ({ slug: element.slug }));
}

export async function generateMetadata({ params }: PageProps<"/docs/crypto-elements/[slug]">): Promise<Metadata> {
  const { slug } = await params;
  const element = cryptoElements.find((e) => e.slug === slug);
  return element
    ? pageMetadata({ title: element.title, description: element.description, path: cryptoElementHref(element.slug) })
    : {};
}

export default async function CryptoElementPage({ params }: PageProps<"/docs/crypto-elements/[slug]">) {
  const { slug } = await params;
  const element = cryptoElements.find((e) => e.slug === slug);
  if (!element) notFound();

  const components = element.uses
    .map((name) => registry.find((item) => item.name === name))
    .filter((item) => item !== undefined);
  const command = `cargo hyuskui add ${[...components.map((item) => componentSlug(item.name)), ...(element.icons ? ["icons"] : [])].join(" ")}`;
  const file = `src/crypto/${element.name}.rs`;
  // A component documented here rather than under Components (Onchain) keeps its API reference.
  const library = registry.find((item) => item.type === "registry:ui" && item.name === element.name);

  return (
    <DocsPage href={cryptoElementHref(element.slug)} title={element.title} description={element.description}>
      <ComponentPreview
        preview={<GpuiPreview name={`crypto/${element.name}`} height={element.height} />}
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
        </Step>
        {element.crates.length > 0 && (
          <Step title="Add the crates">
            <InlineCommand command={cargoAdd(element.crates)} />
            <P>
              <Code>onchain.rs</Code> hashes addresses with Keccak-256 for their EIP-55 checksum.{" "}
              <Code>cargo hyuskui add</Code> runs this for you; you need it only when copying the files by hand.
            </P>
          </Step>
        )}
        <Step title="Copy the pattern">
          <P>
            Paste the code into <Code>{file}</Code> and declare the module. The demo runs on sample data and
            fake addresses; feed it your wallet connection, balances and quotes, and send transactions from the
            handlers.
          </P>
          <CodeBlock code={element.code} title={file} />
        </Step>
      </Steps>
      <ApiReference api={library?.api} />
    </DocsPage>
  );
}
