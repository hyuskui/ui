import type { Metadata } from "next";

import { icons } from "@/__registry__/icons";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";
import { IconGrid } from "@/components/icon-grid";
import { pageMetadata } from "@/lib/metadata";

const description = "Lucide icons and brand marks, shared by every component, block and example.";

export const metadata: Metadata = pageMetadata({ title: "Icons", description, path: "/docs/icons" });

const usage = `use crate::icons::{icon, SEARCH};

// 16px, tinted with the text color.
icon(SEARCH).text_color(theme.muted_foreground)

// Or as raw SVG bytes, wherever an API takes them.
SidebarMenuButton::new("search", "Search").icon(SEARCH)`;

const adding = `lucide! {
    // ...
    ROCKET => r#"<path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z"/>..."#,
}`;

export default function IconsPage() {
  const lucide = icons.filter((icon) => icon.kind === "lucide").length;
  return (
    <DocsPage href="/docs/icons" title="Icons" description={description}>
      <P>
        Every icon hyuskui draws lives in one file, <Code>src/icons.rs</Code>: {lucide} icons from{" "}
        <a href="https://lucide.dev" className="font-medium underline underline-offset-4">Lucide</a> and{" "}
        {icons.length - lucide} brand marks. Components that need icons install it for you, and so does:
      </P>
      <InlineCommand command="cargo hyuskui add icons" />

      <H2>Usage</H2>
      <P>
        Each icon is a constant of SVG bytes named after its Lucide name, like <Code>CHEVRON_DOWN</Code> for{" "}
        <Code>chevron-down</Code>. GPUI tints it with the element&apos;s text color.
      </P>
      <CodeBlock code={usage} />

      <H2>Adding icons</H2>
      <P>
        The file is yours. Copy any icon from lucide.dev and add a line to the <Code>lucide!</Code> list: the name in
        SCREAMING_SNAKE_CASE, then everything between <Code>&lt;svg ...&gt;</Code> and <Code>&lt;/svg&gt;</Code>.
      </P>
      <CodeBlock code={adding} title="src/icons.rs" />

      <H2>All icons</H2>
      <P>Click an icon to copy its name.</P>
      <IconGrid icons={icons} />
    </DocsPage>
  );
}
