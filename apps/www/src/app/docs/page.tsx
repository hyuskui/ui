import type { Metadata } from "next";

import { pageMetadata } from "@/lib/metadata";
import Link from "next/link";

import { CodeBlock } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";

export const metadata: Metadata = pageMetadata({
  title: "Introduction",
  description: "Components for GPUI that you copy into your app and own.",
  path: "/docs",
});

const gpuiSnippet = `div()
    .flex()
    .items_center()
    .gap_2()
    .px_4()
    .h_9()
    .rounded_lg()
    .bg(theme.primary)
    .text_color(theme.primary_foreground)
    .child("Save changes")`;

export default function IntroductionPage() {
  return (
    <DocsPage
      href="/docs"
      title="Introduction"
      description="Components for GPUI that you copy into your app and own."
      badge={<span className="rounded-full border px-2 py-0.5 text-xs text-muted-foreground">Pre-release</span>}
    >
      <P>
        hyuskui is a set of components for{" "}
        <a href="https://github.com/zed-industries/zed/tree/main/crates/gpui" className="font-medium underline underline-offset-4">
          GPUI
        </a>
        , the GPU-accelerated UI framework behind the Zed editor. It is not a crate you depend on. You add a
        component and its source lands in your project, as plain Rust you can read and change.
      </P>

      <H2>Why copy instead of depend?</H2>
      <P>
        A component library you depend on decides your styles for you. When the design needs to change, you end
        up wrapping, overriding, or forking it. With hyuskui the code is already yours: open{" "}
        <Code>src/ui/button.rs</Code> and edit it.
      </P>
      <ul className="ml-6 list-disc space-y-2 leading-7">
        <li>
          <strong>Open code.</strong> Every component is one readable file, built only on <Code>gpui</Code>.
        </li>
        <li>
          <strong>One theme.</strong> All colors and radii come from a single <Code>Theme</Code> global you control.
        </li>
        <li>
          <strong>Familiar styling.</strong> GPUI&apos;s builder API reads like Tailwind, so the styles map one to
          one with the web previews on this site.
        </li>
        <li>
          <strong>Native speed.</strong> Components render on the GPU through Metal, Vulkan, or DirectX.
        </li>
      </ul>

      <H2>It looks like Tailwind</H2>
      <P>
        If you have used Tailwind, GPUI styling will feel familiar. This is the core of the default button:
      </P>
      <CodeBlock code={gpuiSnippet} />

      <H2>About the previews</H2>
      <P>
        GPUI draws native windows, so it cannot run inside a web page. The previews on this site are HTML
        replicas built from the same tokens, sizes and radii as the Rust source. What you see is what the native
        widget draws.
      </P>

      <H2>Status</H2>
      <P>
        hyuskui is pre-release, and component APIs may change. Add components with <Code>cargo hyuskui add</Code>, or
        copy them by hand from each component page. Start with{" "}
        <Link href="/docs/installation" className="font-medium underline underline-offset-4">
          Installation
        </Link>
        .
      </P>
    </DocsPage>
  );
}
