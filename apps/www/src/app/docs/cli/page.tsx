import type { Metadata } from "next";

import { InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";

export const metadata: Metadata = { title: "CLI" };

const commands: [string, string][] = [
  ["hyuskui init", "Writes src/theme.rs and creates src/ui/mod.rs."],
  ["hyuskui add <component...>", "Copies components into src/ui/ and registers them in mod.rs."],
  ["hyuskui diff <component>", "Shows how your copy differs from the latest registry version."],
  ["hyuskui list", "Lists every component in the registry."],
];

export default function CliPage() {
  return (
    <DocsPage
      href="/docs/cli"
      title="CLI"
      description="Add components to your project from the terminal."
      badge={<span className="rounded-full border px-2 py-0.5 text-xs text-muted-foreground">In development</span>}
    >
      <P>
        The <Code>hyuskui</Code> CLI is being built and is not published yet. The commands below show the planned
        interface. Until it ships, copy components from their pages.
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
        The CLI reads the same JSON this site publishes. Each component is served at{" "}
        <Code>/r/&lt;name&gt;.json</Code>, and the full list at <Code>/r/index.json</Code>.
      </P>
    </DocsPage>
  );
}
