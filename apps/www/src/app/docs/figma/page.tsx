import type { Metadata } from "next";

import { DocsPage, H2 } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";

const description = "The theme and core components recreated in Figma, with the same tokens as the Rust code.";

export const metadata: Metadata = pageMetadata({ title: "Figma", description, path: "/docs/figma" });

const FIGMA_URL = "https://www.figma.com/design/dterZV28Wv0ZxiNIsSCV4Z";
const AUTHOR_URL = "https://x.com/hyuskui";

const link = "font-medium underline underline-offset-4";

export default function FigmaPage() {
  return (
    <DocsPage href="/docs/figma" title="Figma" description={description}>
      <H2>Free</H2>
      <ul className="ml-6 list-disc space-y-2 text-[15px] leading-7">
        <li>
          <a href={FIGMA_URL} className={link}>
            hyuskui Design System
          </a>{" "}
          by{" "}
          <a href={AUTHOR_URL} className={link}>
            hyuskui
          </a>{" "}
          - Light and dark theme variables, text styles and core components, kept in step with the code.
        </li>
      </ul>
    </DocsPage>
  );
}
