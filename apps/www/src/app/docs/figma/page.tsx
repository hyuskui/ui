import type { Metadata } from "next";
import Link from "next/link";

import { Code, DocsPage, H2, P } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";

const description = "The theme tokens and core components in Figma, matching the Rust code.";

export const metadata: Metadata = pageMetadata({ title: "Figma", description, path: "/docs/figma" });

const FIGMA_URL = "https://www.figma.com/design/dterZV28Wv0ZxiNIsSCV4Z";

const contents: [string, React.ReactNode][] = [
  [
    "Variables",
    <>
      Every color in <Code>registry/theme.rs</Code>, in a <Code>Theme / Light</Code> and a <Code>Theme / Dark</Code>{" "}
      collection with the same names, plus the five chart colors and the radii. Dev Mode shows the Rust for each
      one, such as <Code>theme.primary</Code> or <Code>theme.radius * 1.5</Code>.
    </>,
  ],
  [
    "Text Styles",
    <>
      Geist and Geist Mono at the sizes the components use, from <Code>text_xs()</Code> to <Code>text_4xl()</Code>.
    </>,
  ],
  [
    "Components",
    <>
      Button (every variant and size), Badge, Input, Checkbox, Switch, Card, Avatar and Alert. They are bound to the
      variables, so a token change reaches every instance.
    </>,
  ],
];

export default function FigmaPage() {
  return (
    <DocsPage href="/docs/figma" title="Figma" description={description}>
      <P>
        The design file is built from the same tokens the components draw with. A designer who picks{" "}
        <Code>primary</Code> in Figma gets the color that <Code>theme.primary</Code> paints in GPUI.
      </P>

      <H2>Free</H2>
      <ul className="ml-6 list-disc space-y-1 text-[15px] leading-7">
        <li>
          <a href={FIGMA_URL} className="font-medium underline underline-offset-4">
            hyuskui Design System
          </a>{" "}
          by hyuskui: the variables, text styles and core components, kept in step with{" "}
          <Code>registry/theme.rs</Code>.
        </li>
      </ul>

      <H2>What&apos;s in the File</H2>
      <ul className="ml-6 list-disc space-y-2 text-[15px] leading-7">
        {contents.map(([title, body]) => (
          <li key={title}>
            <strong>{title}.</strong> {body}
          </li>
        ))}
      </ul>

      <H2>Light and Dark</H2>
      <P>
        The components are bound to <Code>Theme / Light</Code>. For dark designs, use the variables in{" "}
        <Code>Theme / Dark</Code>, which hold <Code>Theme::dark()</Code>. Both themes are on the Foundations page.
      </P>

      <H2>Your Own Theme</H2>
      <P>
        If you edit the colors in your copy of <Code>theme.rs</Code>, duplicate the file and change the same variables.
        The names match the fields of <Code>Theme</Code> one to one. See{" "}
        <Link href="/docs/theming" className="font-medium underline underline-offset-4">
          Theming
        </Link>{" "}
        for the tokens.
      </P>
    </DocsPage>
  );
}
