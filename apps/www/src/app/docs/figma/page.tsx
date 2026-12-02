import type { Metadata } from "next";

import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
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
          for each of the 65 components with its variants and examples, plus AI Elements, Crypto Elements, iOS
          mockups, Forms, Blocks and Charts. Kept in step with the code.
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
          : base color, theme, chart colors, radius and font, or any color with its color picker. Switch any frame
          between light and dark, and paste a Create link to apply that theme in Figma. Waiting for Figma&apos;s
          review. Source:{" "}
          <a href="https://github.com/hyuskui/figma-create" className={link}>
            hyuskui/figma-create
          </a>
          .
        </li>
      </ul>

      <H2>How to use</H2>
      <Steps>
        <Step title="Get the file">
          <P>
            Open{" "}
            <a href={FIGMA_URL} className={link}>
              hyuskui Design System
            </a>{" "}
            on Figma Community and click <strong>Open in Figma</strong>. Figma puts a copy in your drafts, so you can
            change it freely.
          </P>
        </Step>
        <Step title="Run hyuskui create">
          <P>
            In your copy, open <strong>Actions</strong> (<Code>⌘K</Code> on Mac, <Code>Ctrl+K</Code> on Windows),
            search for <strong>hyuskui create</strong> and run it. Until Figma approves the plugin, install it from{" "}
            <a href="https://github.com/hyuskui/figma-create" className={link}>
              its repository
            </a>{" "}
            in the Figma desktop app: Plugins → Development → Import plugin from manifest, then pick its{" "}
            <Code>manifest.json</Code>.
          </P>
        </Step>
        <Step title="Pick a theme and apply it">
          <P>
            Choose a <strong>Base color</strong>, <strong>Theme</strong>, <strong>Chart color</strong>,{" "}
            <strong>Radius</strong> and <strong>Font</strong>, the same options as{" "}
            <a href="/create" className={link}>
              Create
            </a>
            . For a color that isn&apos;t a preset, click the rainbow swatch at the end of a row to open the color
            picker. Press <strong>Apply</strong>. The plugin rewrites the file&apos;s variables, so every component
            follows, and opens the <strong>Create</strong> page, the same dashboard Create previews.
          </P>
          <P>
            In light mode a base color only tints the gray panels, text and borders; the background stays white, as on
            Create. The background and cards take the base color in dark mode.
          </P>
        </Step>
        <Step title="Switch light and dark">
          <P>
            Under <strong>Mode</strong>, pick <strong>Selection</strong> or <strong>Current page</strong>, then{" "}
            <strong>Light</strong> or <strong>Dark</strong>. The plugin rebinds those layers to the matching theme
            variables, so you can show both modes side by side.
          </P>
        </Step>
        <Step title="Move a theme between Figma and code">
          <P>
            <strong>Copy /create link</strong> opens the same theme on Create, where <strong>Get Code</strong> gives
            you its <Code>theme.rs</Code>. To bring a theme from Create into Figma, copy its link, paste it under{" "}
            <strong>Settings</strong> in the plugin, press <strong>Import</strong>, then <strong>Apply</strong>. Custom
            colors from the color picker don&apos;t fit in a Create link; use <strong>Export</strong> and{" "}
            <strong>Import</strong> to keep them.
          </P>
        </Step>
      </Steps>
    </DocsPage>
  );
}
