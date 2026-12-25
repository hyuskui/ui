import type { Metadata } from "next";
import Link from "next/link";

import { registry } from "@/__registry__";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";
import { iosHref, iosSlug, isIosPage } from "@/lib/registry-types";

const description = "Components built for iPhone: tab bars, navigation stacks, sheets and swipe actions, in GPUI.";

export const metadata: Metadata = pageMetadata({ title: "iOS", description, path: "/docs/ios" });

const all = registry.filter(isIosPage);
// Store integrations have no screen of their own, so they get a link instead of a screenshot.
const components = all.filter((item) => item.example);
const integrations = all.filter((item) => !item.example);

export default function IosPage() {
  return (
    <DocsPage href="/docs/ios" title="iOS" description={description}>
      <P>
        The desktop and web components are made for a mouse and keyboard: hover states, menus, small controls. A phone
        works differently, so the iOS set is its own: 44pt touch targets, Apple&apos;s type scale, and the gestures
        people expect, such as swiping a row, dragging a sheet and swiping from the edge to go back.
      </P>
      <P>
        They are still GPUI and Rust, running on GPUI&apos;s native iOS backend (UIKit and Metal), and they read the
        same <Code>crate::theme</Code> as everything else. On the web and desktop they answer to the mouse, which is
        how the previews on these pages work.
      </P>

      <div className="grid grid-cols-2 gap-4 sm:grid-cols-3">
        {components.map((item) => {
          const slug = iosSlug(item.name);
          return (
            <Link
              key={item.name}
              href={iosHref(item.name)}
              className="group flex flex-col gap-2 rounded-xl border p-3 transition-colors hover:bg-muted/50"
            >
              <div className="overflow-hidden rounded-[18px] border bg-muted">
                {/* eslint-disable-next-line @next/next/no-img-element -- static screenshots, already sized */}
                <img src={`/ios/${slug}.png`} alt="" className="aspect-[393/852] w-full dark:hidden" />
                {/* eslint-disable-next-line @next/next/no-img-element */}
                <img src={`/ios/${slug}-dark.png`} alt="" className="hidden aspect-[393/852] w-full dark:block" />
              </div>
              <span className="text-sm font-medium">{item.title}</span>
            </Link>
          );
        })}
      </div>

      {integrations.length > 0 && (
        <P>
          {integrations.map((item, i) => (
            <span key={item.name}>
              {i > 0 && ", "}
              <Link href={iosHref(item.name)} className="font-medium underline underline-offset-4">
                {item.title}
              </Link>
            </span>
          ))}{" "}
          connects the Paywall to the App Store, and has no screen of its own.
        </P>
      )}

      <H2>Installation</H2>
      <P>
        For a new app, start with <Code>cargo hyuskui new my-app</Code>: it creates a crate that runs on iPhone and
        Android, with GPUI&apos;s iOS backend already set up.{" "}
        <Link href="/docs/installation#iphone-and-android" className="font-medium underline underline-offset-4">
          Start a phone app
        </Link>
        . Then add components with the CLI. Every iOS component also brings the shared kit it builds on.
      </P>
      <InlineCommand command="cargo hyuskui add ios/nav-stack ios/list ios/tab-bar" />
      <P>
        In an existing project, build your app for iOS with GPUI&apos;s iOS backend, <Code>gpui_platform_ios</Code>. It needs Rust 1.100. Turn on{" "}
        <Code>runtime_shaders</Code> if you don&apos;t have Xcode&apos;s Metal Toolchain installed:
      </P>
      <CodeBlock
        title="Cargo.toml"
        code={`[dependencies]
gpui = "0.3"
gpui_platform = { version = "0.3", features = ["runtime_shaders"] }

[target.'cfg(target_os = "ios")'.dependencies]
gpui_platform_ios = "0.3"`}
      />

      <H2>Try the gallery</H2>
      <P>
        <Code>apps/ios</Code> in the repository runs every demo in the iOS Simulator, the iOS set first. Boot a
        simulator, then:
      </P>
      <InlineCommand command="apps/ios/run-simulator.sh ios/nav_stack" />

      <H2>Status</H2>
      <P>
        Experimental. GPUI&apos;s iOS backend is new, and CI checks that every iOS component compiles for the iOS
        Simulator. The{" "}
        <Link href="/docs/android" className="font-medium underline underline-offset-4">
          Android set
        </Link>{" "}
        runs on gpui-mobile.
      </P>
    </DocsPage>
  );
}
