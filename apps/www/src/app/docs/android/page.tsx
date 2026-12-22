import type { Metadata } from "next";
import Link from "next/link";

import { CodeBlock } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";

const description = "Components built for Android phones, in GPUI, running on Android through gpui-mobile.";

export const metadata: Metadata = pageMetadata({ title: "Android", description, path: "/docs/android" });

function A({ href, children }: { href: string; children: React.ReactNode }) {
  return (
    <a href={href} className="font-medium underline underline-offset-4">
      {children}
    </a>
  );
}

export default function AndroidPage() {
  return (
    <DocsPage href="/docs/android" title="Android" description={description}>
      <P>
        The components under{" "}
        <Link href="/docs/components" className="font-medium underline underline-offset-4">
          Components
        </Link>{" "}
        are made for a mouse and keyboard. Like the{" "}
        <Link href="/docs/ios" className="font-medium underline underline-offset-4">
          iOS set
        </Link>
        , the Android set is its own: Material 3 sizes and type, and the gestures Android users expect. It is still
        GPUI and Rust, and it reads the same <Code>crate::theme</Code> as everything else.
      </P>

      <H2>GPUI on Android</H2>
      <P>
        GPUI does not support Android yet. Zed ships backends for macOS, Windows, Linux, the web and iOS, but none for
        Android. So hyuskui runs its Android set on <A href="https://github.com/itsbalamurali/gpui-mobile">gpui-mobile</A>,
        a community platform layer that implements GPUI&apos;s <Code>Platform</Code> trait for Android. It builds on
        the same <Code>gpui</Code> 0.3 from crates.io, draws with wgpu on Vulkan (or GL ES 3.0), and lays out text with
        cosmic-text. It needs Android 8.0 (API 26) or later, the Android NDK and{" "}
        <A href="https://github.com/nickelc/cargo-ndk">cargo-ndk</A>.
      </P>
      <CodeBlock
        title="Cargo.toml"
        code={`[dependencies]
gpui = "0.3"

[target.'cfg(target_os = "android")'.dependencies]
gpui-mobile = { git = "https://github.com/itsbalamurali/gpui-mobile" }`}
      />
      <P>
        gpui-mobile is maintained outside Zed and hyuskui, and it is offered under Apache-2.0, GPL-3.0 or AGPL-3.0. When
        GPUI gains its own Android backend, the Android set will move to it, as the iOS set uses GPUI&apos;s{" "}
        <Code>gpui_platform_ios</Code>.
      </P>

      <H2>Status</H2>
      <P>Not released. There are no Android components to install yet.</P>
    </DocsPage>
  );
}
