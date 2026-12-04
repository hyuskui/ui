import type { Metadata } from "next";
import Link from "next/link";

import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, H3, P } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";

const description = "Connect your AI assistant to the hyuskui registry with the hosted MCP server.";

export const metadata: Metadata = pageMetadata({ title: "MCP Server", description, path: "/docs/mcp" });

const MCP_URL = "https://ui.hyuskui.com/mcp";

const prompts = [
  "Find a hyuskui component for picking a date range and add it.",
  "Build a send screen like the Send Form crypto element.",
  "Use the sidebar-07 block as the layout for this app.",
  "What builder methods does Data Table have?",
];

const tools: [string, React.ReactNode][] = [
  [
    "search",
    <>
      Finds components, iOS components, AI Elements, Crypto Elements, blocks and charts by name or purpose.
    </>,
  ],
  [
    "get_component",
    <>
      A component&apos;s install command, what it depends on, its API (types, builder methods and enum variants) and
      its example. Pass <Code>include_source</Code> for the full Rust source.
    </>,
  ],
  [
    "get_example",
    <>
      The full source of an AI or Crypto Elements pattern, a block, a chart or a component example, with the{" "}
      <Code>cargo hyuskui add</Code> command for the components it uses.
    </>,
  ],
  [
    "get_setup",
    <>
      Project setup (the pinned Zed commit and <Code>theme::init</Code>), the CLI, component patterns and theming:
      the same guide as the <Link href="/docs/skills" className="font-medium underline underline-offset-4">hyuskui skill</Link>.
    </>,
  ],
];

export default function McpPage() {
  return (
    <DocsPage href="/docs/mcp" title="MCP Server" description={description}>
      <P>
        The hyuskui MCP server lets AI assistants browse the registry: every component, pattern, block and chart, with
        its API, example code and install command. It&apos;s hosted at <Code>{MCP_URL}</Code>, so there is nothing to
        install or keep up to date, and it always matches this site. For example, you can ask:
      </P>
      <ul className="ml-6 list-disc space-y-1 text-[15px] leading-7 italic">
        {prompts.map((prompt) => (
          <li key={prompt}>{prompt}</li>
        ))}
      </ul>
      <P>
        The server is read-only and needs no account. It never edits your project: your assistant installs components
        with <Code>cargo hyuskui add</Code>, as you would.
      </P>

      <H2>Install</H2>
      <H3>Claude Code</H3>
      <InlineCommand command={`claude mcp add --transport http hyuskui ${MCP_URL}`} />
      <H3>Codex</H3>
      <P>
        Add to <Code>~/.codex/config.toml</Code>:
      </P>
      <CodeBlock code={`[mcp_servers.hyuskui]\nurl = "${MCP_URL}"`} lang="toml" />
      <H3>Cursor</H3>
      <P>
        Add to <Code>.cursor/mcp.json</Code>:
      </P>
      <CodeBlock code={JSON.stringify({ mcpServers: { hyuskui: { url: MCP_URL } } }, null, 2)} lang="json" />
      <H3>VS Code</H3>
      <P>
        Add to <Code>.vscode/mcp.json</Code>:
      </P>
      <CodeBlock code={JSON.stringify({ servers: { hyuskui: { type: "http", url: MCP_URL } } }, null, 2)} lang="json" />
      <P>Other clients: use the URL above with the Streamable HTTP transport.</P>

      <H2>Tools</H2>
      {tools.map(([name, body]) => (
        <div key={name} className="flex flex-col gap-2">
          <H3>
            <Code>{name}</Code>
          </H3>
          <P>{body}</P>
        </div>
      ))}

      <H2>MCP or Skill?</H2>
      <P>
        Use both if your assistant supports them. The{" "}
        <Link href="/docs/skills" className="font-medium underline underline-offset-4">skill</Link> teaches it how to
        work in a hyuskui project; the MCP server lets it look up any component&apos;s API and example code on demand.
      </P>
    </DocsPage>
  );
}
