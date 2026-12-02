import type { Metadata } from "next";

import { pageMetadata } from "@/lib/metadata";

import { InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";

export const metadata: Metadata = pageMetadata({
  title: "CLI",
  description: "Add components to your project from the command line.",
  path: "/docs/cli",
});

const commands: [string, string][] = [
  ["cargo hyuskui init", "Writes src/theme.rs, creates src/ui/mod.rs, and declares both modules in main.rs or lib.rs."],
  ["cargo hyuskui add <component...>", "Copies components into src/ui/ and registers them in mod.rs. Runs init first if needed. --all adds everything; --overwrite replaces existing files."],
  ["cargo hyuskui diff <component>", "Shows how your copy differs from the latest registry version."],
  ["cargo hyuskui list", "Lists every component in the registry."],
];

export default function CliPage() {
  return (
    <DocsPage
      href="/docs/cli"
      title="CLI"
      description="Add components to your project from the command line."
    >
      <P>
        Install the <Code>hyuskui</Code> crate with cargo, then run <Code>cargo hyuskui</Code> from
        anywhere inside your project. The components are bundled into the binary, so it works offline.
      </P>
      <InlineCommand command="cargo install hyuskui" />

      <H2>Commands</H2>
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <tbody>
            {commands.map(([cmd, what]) => (
              <tr key={cmd} className="border-b last:border-0">
                <td className="w-2/5 px-4 py-2.5 font-mono text-xs">{cmd}</td>
                <td className="px-4 py-2.5 text-muted-foreground">{what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <H2>Registry</H2>
      <P>
        The CLI ships the same components this site shows. This site also publishes them as JSON at{" "}
        <Code>/r/&lt;name&gt;.json</Code>, with the full list at <Code>/r/index.json</Code>.
      </P>

      <H2>Starring the repo</H2>
      <P>
        After your first <Code>init</Code> or <Code>add</Code>, the CLI asks once whether to star hyuskui/ui on GitHub. It
        stars only if you answer y, through your own GitHub CLI login (<Code>gh</Code>); without <Code>gh</Code> it prints
        the link instead. It never asks again, and never in CI, without a terminal, or with <Code>HYUSKUI_NO_STAR</Code>{" "}
        set.
      </P>
    </DocsPage>
  );
}
