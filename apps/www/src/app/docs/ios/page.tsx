import type { Metadata } from "next";
import Link from "next/link";

import { DocsPage, H2, P } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";

const description = "Native iOS components, separate from the desktop and web set.";

export const metadata: Metadata = pageMetadata({ title: "iOS", description, path: "/docs/ios" });

export default function iOSPage() {
  return (
    <DocsPage href="/docs/ios" title="iOS" description={description}>
      <P>
        The components under{" "}
        <Link href="/docs/components" className="font-medium underline underline-offset-4">
          Components
        </Link>{" "}
        are GPUI. The same code draws them on macOS, Windows, Linux and the web, so those pages cover desktop and
        web together.
      </P>
      <P>
        iOS is different. It has its own native UI toolkit (SwiftUI and UIKit) and its own conventions for navigation, controls and
        gestures. Rather than stretch the desktop components onto a phone, hyuskui will ship a separate iOS set that
        is built on the native toolkit and documented here.
      </P>

      <H2>Status</H2>
      <P>Not started. There are no iOS components to install yet.</P>
    </DocsPage>
  );
}
