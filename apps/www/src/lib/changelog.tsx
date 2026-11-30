import Link from "next/link";

import { Code, H3, P } from "@/components/docs-page";

/**
 * Entries on /docs/changelog and /rss.xml, newest first. Titles follow ui.shadcn.com:
 * "Month Year - What shipped". Keep every claim true to the git history.
 */
export type ChangelogEntry = {
  /** ISO date the work shipped. */
  date: string;
  title: string;
  /** One or two plain sentences, for the RSS feed. */
  summary: string;
  body: React.ReactNode;
};

function A({ href, children }: { href: string; children: React.ReactNode }) {
  const external = href.startsWith("http");
  return external ? (
    <a href={href} className="font-medium underline underline-offset-4">
      {children}
    </a>
  ) : (
    <Link href={href} className="font-medium underline underline-offset-4">
      {children}
    </Link>
  );
}

function List({ items }: { items: React.ReactNode[] }) {
  return (
    <ul className="ml-6 flex list-disc flex-col gap-2 leading-7 text-foreground/90">
      {items.map((item, ix) => (
        <li key={ix}>{item}</li>
      ))}
    </ul>
  );
}

export const changelog: ChangelogEntry[] = [
  {
    date: "2026-12-01",
    title: "Open Source, cargo install and Blocks",
    summary:
      "hyuskui is open source under MIT, the CLI installs with cargo install hyuskui and runs as cargo hyuskui, and a Blocks gallery opens with 16 sidebar blocks.",
    body: (
      <>
        <P>
          hyuskui is now open source. The components, the CLI and this site live at{" "}
          <A href="https://github.com/hyuskui/ui">github.com/hyuskui/ui</A> under the MIT license.
        </P>
        <H3>cargo install hyuskui</H3>
        <P>
          The CLI is on crates.io. Install it with <Code>cargo install hyuskui</Code> and it runs as a cargo subcommand:{" "}
          <Code>cargo hyuskui init</Code>, <Code>add</Code>, <Code>list</Code> and <Code>diff</Code>. The registry is
          built into the binary, so it works offline. See the <A href="/docs/cli">CLI docs</A>.
        </P>
        <H3>Blocks</H3>
        <P>
          A new <A href="/blocks">Blocks</A> gallery shows larger pieces built from the components, starting with
          shadcn&apos;s 16 sidebar layouts.
        </P>
        <H3>Also in this release</H3>
        <List
          items={[
            <>Code Block highlights syntax per language.</>,
            <>Charts animate like Recharts: areas wipe in, lines draw along their length, and data changes morph.</>,
            <>
              An agent skill teaches AI assistants the components, the CLI and GPUI patterns. See{" "}
              <A href="/docs/skills">Skills</A>.
            </>,
            <>
              Component pages cover desktop and web together, since the same GPUI code draws both.{" "}
              <A href="/docs/ios">iOS</A> and <A href="/docs/android">Android</A> get their own pages for their own
              native components.
            </>,
            <>The registry now has 64 components.</>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-11-30",
    title: "Charts and Data Table",
    summary:
      "Native GPUI charts (area, bar, line, pie, radar and radial) with a gallery of 65 examples, plus a sortable, filterable Data Table.",
    body: (
      <>
        <P>
          Charts are drawn natively by GPUI, with no JavaScript. <Code>cargo hyuskui add chart</Code> adds{" "}
          <Code>Chart</Code> for area, bar and line charts, along with <Code>PieChart</Code>, <Code>RadarChart</Code>{" "}
          and <Code>RadialChart</Code>. They come with axes, legends and tooltips.
        </P>
        <P>
          The <A href="/charts">charts gallery</A> has 65 examples across the Area, Bar, Line, Pie, Radar, Radial and
          Tooltips tabs. Open one and copy its code.
        </P>
        <H3>Data Table</H3>
        <P>
          <A href="/docs/components/data-table">Data Table</A> is a table you can sort, filter, select rows in and
          page through.
        </P>
      </>
    ),
  },
  {
    date: "2026-11-30",
    title: "Chat Components",
    summary:
      "Seven components for chat and agent interfaces: Message, Bubble, Marker, Attachment, Trace, Message Scroller and Questionnaire.",
    body: (
      <>
        <P>Seven components for chat and agent interfaces:</P>
        <List
          items={[
            <>
              <A href="/docs/components/message">Message</A>: a conversation row with avatar, header and footer.
            </>,
            <>
              <A href="/docs/components/bubble">Bubble</A>: a framed message surface with variants and reactions.
            </>,
            <>
              <A href="/docs/components/marker">Marker</A>: an inline status, a note, or a labeled separator.
            </>,
            <>
              <A href="/docs/components/attachment">Attachment</A>: a file card with media, upload state and actions.
            </>,
            <>
              <A href="/docs/components/trace">Trace</A>: the steps an agent takes, each with a status and expandable
              detail.
            </>,
            <>
              <A href="/docs/components/message-scroller">Message Scroller</A>: a transcript that follows new
              messages.
            </>,
            <>
              <A href="/docs/components/questionnaire">Questionnaire</A>: a multi-step form with choices, shortcuts
              and validation.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-11-30",
    title: "Introducing hyuskui",
    summary:
      "Copy-and-own UI components for GPUI, Zed's Rust UI framework, in the spirit of shadcn/ui. The previews on this site are the real components compiled to WebAssembly.",
    body: (
      <>
        <P>
          hyuskui is a set of UI components for <A href="https://github.com/zed-industries/zed/tree/main/crates/gpui">GPUI</A>, the GPU-accelerated Rust UI
          framework behind Zed. Like shadcn/ui, it isn&apos;t a library you depend on: the CLI copies each
          component&apos;s source into your project, and from then on the code is yours.
        </P>
        <P>
          Every preview on this site is the real Rust component, compiled to WebAssembly and drawn by GPUI in your
          browser. One <Code>Theme</Code> struct controls every color and radius. See{" "}
          <A href="/docs/theming">Theming</A>.
        </P>
        <P>
          The first release covers forms and inputs (with IME, selection and clipboard), overlays (Dialog, Sheet,
          Drawer, Popover, menus, Tooltip and Toast), navigation, layout and display components, animated the way their
          shadcn counterparts are. Browse them all under <A href="/docs/components">Components</A>.
        </P>
      </>
    ),
  },
];

/** "December 2026 - Open Source, cargo install and Blocks", as shadcn titles its entries. */
export function entryHeading(entry: ChangelogEntry) {
  const month = new Date(`${entry.date}T00:00:00Z`).toLocaleDateString("en-US", {
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  });
  return `${month} - ${entry.title}`;
}
