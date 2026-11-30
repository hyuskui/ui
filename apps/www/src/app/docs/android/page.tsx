import type { Metadata } from "next";
import Link from "next/link";

import { DocsPage, H2, P } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";

const description = "Native Android components, separate from the desktop and web set.";

export const metadata: Metadata = pageMetadata({ title: "Android", description, path: "/docs/android" });

export default function AndroidPage() {
  return (
    <DocsPage href="/docs/android" title="Android" description={description}>
      <P>
        The components under{" "}
        <Link href="/docs/components" className="font-medium underline underline-offset-4">
          Components
        </Link>{" "}
        are GPUI. The same code draws them on macOS, Windows, Linux and the web, so those pages cover desktop and
        web together.
      </P>
      <P>
        Android is different. It has its own native UI toolkit (Jetpack Compose and Material) and its own conventions for navigation, controls and
        gestures. Rather than stretch the desktop components onto a phone, hyuskui will ship a separate Android set that
        is built on the native toolkit and documented here.
      </P>

      <H2>Status</H2>
      <P>Not started. There are no Android components to install yet.</P>
    </DocsPage>
  );
}
