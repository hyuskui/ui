import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { registry } from "@/__registry__";
import { ApiReference } from "@/components/api-reference";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";
import { IosPreview, IosScreenshot } from "@/components/ios-preview";
import { StarNote } from "@/components/star-note";
import { hasSetup, StoreSetup } from "@/components/store-setup";
import { pageMetadata } from "@/lib/metadata";
import { iosHref, iosSlug, isIosPage, sharedApi } from "@/lib/registry-types";

const components = registry.filter(isIosPage);

export function generateStaticParams() {
  return components.map((item) => ({ slug: iosSlug(item.name) }));
}

export async function generateMetadata({ params }: PageProps<"/docs/ios/[slug]">): Promise<Metadata> {
  const { slug } = await params;
  const item = components.find((c) => iosSlug(c.name) === slug);
  return item
    ? pageMetadata({ title: `${item.title} (iOS)`, description: item.description, path: iosHref(item.name) })
    : {};
}

/** The example's `//!` header: its first line is the title, the rest says what to try. */
function exampleNote(code: string) {
  const header = code
    .split("\n")
    .filter((line) => line.startsWith("//!"))
    .map((line) => line.replace(/^\/\/! ?/, ""))
    .filter((line) => line && !line.startsWith("@"));
  return header.slice(1).join(" ");
}

function stripHeader(code: string) {
  const lines = code.split("\n");
  let i = 0;
  while (i < lines.length && lines[i].startsWith("//!")) i++;
  while (i < lines.length && lines[i].trim() === "") i++;
  return lines.slice(i).join("\n");
}

export default async function IosComponentPage({ params }: PageProps<"/docs/ios/[slug]">) {
  const { slug } = await params;
  const item = components.find((c) => iosSlug(c.name) === slug);
  if (!item) notFound();

  const moduleName = item.name.replace(/^ios\//, "");
  const source = item.files[0];
  const example = item.example ?? "";
  const note = exampleNote(example);
  const api = sharedApi(item.dependencies);

  return (
    <DocsPage href={iosHref(item.name)} title={item.title} description={item.description}>
      {/* Payment stores have nothing to look at; their pages show setup instead. */}
      {example && (
        <div className="flex flex-col gap-3">
          <div className="flex flex-wrap justify-center gap-6 rounded-xl border bg-muted/30 px-4 py-8">
            <figure className="flex flex-col items-center gap-3">
              <IosPreview name={item.name} />
              <figcaption className="text-xs text-muted-foreground">Live, in your browser</figcaption>
            </figure>
            <figure className="flex flex-col items-center gap-3">
              <IosScreenshot slug={slug} alt={`${item.title} in the iOS Simulator`} />
              <figcaption className="text-xs text-muted-foreground">iOS Simulator, iPhone 15 Pro</figcaption>
            </figure>
          </div>
          {note && <P>{note}</P>}
        </div>
      )}

      <H2>Installation</H2>
      <InlineCommand command={`cargo hyuskui add ios/${slug}`} />
      <P>
        Copies{" "}
        {item.files.map((file, i) => (
          <span key={file.path}>
            {i > 0 && (i === item.files.length - 1 ? " and " : ", ")}
            <Code>src/{file.path}</Code>
          </span>
        ))}
        {item.dependencies.includes("ios/kit") ? (
          <>
            {" "}and the shared <Code>src/ios/kit.rs</Code> into your project, along with the theme
            {item.dependencies.includes("icons") ? " and icons" : ""}
          </>
        ) : item.dependencies.includes("push") ? (
          <>
            {" "}into your project, along with the notification API in <Code>src/ui/push.rs</Code> and the link
            API it opens tapped links with, <Code>src/ui/deep_links.rs</Code>
          </>
        ) : api ? (
          <>
            {" "}into your project, along with the {api[1]} in <Code>src/ui/{api[0]}.rs</Code>
          </>
        ) : (
          " into your project"
        )}
        , and registers the modules in <Code>src/ios/mod.rs</Code>.
      </P>
      <StarNote />

      <H2>Usage</H2>
      <CodeBlock code={`use crate::ios::${moduleName}::*;`} />
      {example ? (
        <>
          <CodeBlock code={stripHeader(example)} title="Example" />

          {/* Components that bring native code (the QR scanner) show its setup and every file. */}
          {hasSetup(item.name) ? (
            <StoreSetup name={item.name} files={item.files} />
          ) : (
            <>
              <H2>Source</H2>
              <CodeBlock code={source.content} title={`src/ios/${moduleName}.rs`} />
            </>
          )}
        </>
      ) : (
        <StoreSetup name={item.name} files={item.files} />
      )}

      <ApiReference api={item.api} />
    </DocsPage>
  );
}
