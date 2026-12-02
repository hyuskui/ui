import type { Metadata } from "next";

import { DocsPage, H2 } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";

const description = "The hyuskui design system in Figma, with the same tokens as the Rust code, and a plugin to re-theme it.";

export const metadata: Metadata = pageMetadata({ title: "Figma", description, path: "/docs/figma" });

const FIGMA_URL = "https://www.figma.com/community/file/1709816637709622574/hyuskui-design-system";
const PLUGIN_URL = "https://www.figma.com/community/plugin/1709817922198842328";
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
          - Light and dark theme variables, a Tailwind color palette, spacing, radius and type tokens, a page
          for each of the 65 components with its variants and examples, plus AI Elements, Crypto Elements, Forms,
          Blocks and Charts. Kept in step with the code.
        </li>
      </ul>

      <H2>Plugin</H2>
      <ul className="ml-6 list-disc space-y-2 text-[15px] leading-7">
        <li>
          <a href={PLUGIN_URL} className={link}>
            hyuskui create
          </a>{" "}
          - Re-themes the design system file with the same choices as{" "}
          <a href="/create" className={link}>
            Create
          </a>
          : base color, theme, chart colors, radius and font. Switch any frame between light and dark, and paste a
          Create link to apply that theme in Figma. Waiting for Figma&apos;s review. Source:{" "}
          <a href="https://github.com/hyuskui/figma-create" className={link}>
            hyuskui/figma-create
          </a>
          .
        </li>
      </ul>
    </DocsPage>
  );
}
