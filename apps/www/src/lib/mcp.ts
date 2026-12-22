import { registry } from "@/__registry__";
import { aiElements } from "@/__registry__/ai";
import { blocks } from "@/__registry__/blocks";
import { charts } from "@/__registry__/charts";
import { cryptoElements } from "@/__registry__/crypto";
import { skill } from "@/__registry__/skill";
import { aiElementHref } from "@/lib/ai-elements";
import { cargoAdd, cryptoElementHref } from "@/lib/crypto-elements";
import { siteUrl } from "@/lib/metadata";
import { androidHref, componentHref, componentSlug, iosHref, type RegistryItem } from "@/lib/registry-types";

/**
 * The hyuskui MCP server, served at /mcp (see app/mcp/route.ts). It speaks MCP's Streamable HTTP
 * transport statelessly: each POST carries one JSON-RPC message and gets one JSON reply, so it needs
 * no session store and no SDK. Every tool is read-only and answers from the registry this site is
 * built from, so it can never describe a component the CLI can't add.
 */

const SUPPORTED_VERSIONS = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const SERVER_VERSION = "0.1.0";

const INSTRUCTIONS = `hyuskui is shadcn/ui for GPUI, Zed's Rust UI framework. Components are copied into the user's project with \`cargo hyuskui add <name>\` and then belong to the user; there is no library dependency.
Before writing GPUI UI: call get_setup once for project setup, CLI usage and component patterns. Use search to find a component, pattern, block or chart, get_component for a component's API and example, and get_example for an AI Elements, Crypto Elements, block or chart source. Install with the command these tools return instead of writing components by hand.`;

type Kind = "component" | "ios" | "android" | "lib" | "ai" | "crypto" | "block" | "chart";
const KINDS: Kind[] = ["component", "ios", "android", "lib", "ai", "crypto", "block", "chart"];

type Entry = {
  kind: Kind;
  /** The name tools take, e.g. `data-table`, `ios/sheet`, `swap-card`, `sidebar-07`, `area_interactive`. */
  name: string;
  title: string;
  description: string;
  url: string;
};

const kindOfItem = (item: RegistryItem): Kind =>
  item.type === "registry:ios"
    ? "ios"
    : item.type === "registry:android"
      ? "android"
      : item.type === "registry:lib"
        ? "lib"
        : "component";

/** `ios/sheet` and `android/bottom-sheet` keep their prefix; everything else is its slug. */
const itemName = (item: RegistryItem) => {
  const [, prefix, rest] = item.name.match(/^(ios|android)\/(.*)$/) ?? [];
  return prefix ? `${prefix}/${componentSlug(rest)}` : componentSlug(item.name);
};

const itemUrl = (item: RegistryItem) =>
  item.type === "registry:ios"
    ? iosHref(item.name)
    : item.type === "registry:android"
      ? androidHref(item.name)
      : item.type === "registry:ui"
        ? componentHref(item.name)
        : "/docs";

const entries: Entry[] = [
  ...registry.map((item) => ({
    kind: kindOfItem(item),
    name: itemName(item),
    title: item.title,
    description: item.description,
    url: itemUrl(item),
  })),
  ...aiElements.map((e) => ({ kind: "ai" as const, name: e.slug, title: e.title, description: e.description, url: aiElementHref(e.slug) })),
  ...cryptoElements.map((e) => ({
    kind: "crypto" as const,
    name: e.slug,
    title: e.title,
    description: e.description,
    url: cryptoElementHref(e.slug),
  })),
  ...blocks.map((b) => ({ kind: "block" as const, name: b.id, title: b.title, description: b.description, url: `/blocks/${b.type}#${b.id}` })),
  ...charts.map((c) => ({ kind: "chart" as const, name: c.name, title: c.title, description: c.description, url: `/charts/${c.type}` })),
];

/** `Data_Table`, `data-table` and `data table` all name the same thing. */
const normalize = (name: string) => name.trim().toLowerCase().replace(/[\s_]+/g, "-");

function findItem(name: string) {
  const wanted = normalize(name);
  return registry.find((item) => normalize(itemName(item)) === wanted || normalize(item.name) === wanted || normalize(item.title) === wanted);
}

/** The install command for a pattern that imports `uses` from `crate::ui`, as its docs page shows it. */
function installFor(uses: string[], icons: boolean) {
  const names = uses.filter((name) => registry.some((item) => item.name === name)).map(componentSlug);
  if (icons) names.push("icons");
  return names.length ? `cargo hyuskui add ${names.join(" ")}` : null;
}

// ---------------------------------------------------------------------------------------------
// Tools

type ToolResult = { content: { type: "text"; text: string }[]; isError?: boolean };
const text = (body: string): ToolResult => ({ content: [{ type: "text", text: body }] });
const toolError = (body: string): ToolResult => ({ content: [{ type: "text", text: body }], isError: true });

const fence = (code: string, lang = "rust") => "```" + lang + "\n" + code.trimEnd() + "\n```";

function search(args: Record<string, unknown>): ToolResult {
  const query = typeof args.query === "string" ? args.query.toLowerCase().trim() : "";
  const kind = typeof args.kind === "string" ? args.kind : undefined;
  if (kind !== undefined && !KINDS.includes(kind as Kind))
    return toolError(`Unknown kind "${kind}". Use one of: ${KINDS.join(", ")}.`);
  const limit = Math.min(Math.max(Number(args.limit) || 25, 1), 200);

  const pool = entries.filter((e) => !kind || e.kind === kind);
  const terms = query.split(/\s+/).filter(Boolean);
  const scored = pool
    .map((entry) => {
      if (terms.length === 0) return { entry, score: 1 };
      const name = `${entry.name} ${entry.title}`.toLowerCase();
      const haystack = `${name} ${entry.description}`.toLowerCase();
      let score = 0;
      for (const term of terms) {
        if (name.includes(term)) score += 3;
        else if (haystack.includes(term)) score += 1;
      }
      if (normalize(entry.name) === normalize(query) || entry.title.toLowerCase() === query) score += 10;
      return { entry, score };
    })
    .filter(({ score }) => score > 0)
    .sort((a, b) => b.score - a.score || a.entry.title.localeCompare(b.entry.title));

  if (scored.length === 0)
    return text(`Nothing matches "${query}"${kind ? ` in ${kind}` : ""}. Try a broader query, or search without a query to list everything.`);

  const shown = scored.slice(0, limit);
  const lines = shown.map(
    ({ entry }) => `- \`${entry.name}\` (${entry.kind}) ${entry.title}: ${entry.description} ${siteUrl}${entry.url}`,
  );
  const more = scored.length > shown.length ? `\n\n${scored.length - shown.length} more; raise limit or narrow the query.` : "";
  return text(
    `${scored.length} result${scored.length === 1 ? "" : "s"}. Use get_component for kinds component, ios, android and lib; get_example for ai, crypto, block and chart.\n\n${lines.join("\n")}${more}`,
  );
}

function getComponent(args: Record<string, unknown>): ToolResult {
  if (typeof args.name !== "string" || !args.name.trim()) return toolError("`name` is required, e.g. \"button\" or \"ios/sheet\".");
  const item = findItem(args.name);
  if (!item) {
    const pattern = entries.find((e) => ["ai", "crypto", "block", "chart"].includes(e.kind) && normalize(e.name) === normalize(args.name as string));
    return toolError(
      pattern
        ? `"${args.name}" is a ${pattern.kind} pattern, not a component. Call get_example with name "${pattern.name}".`
        : `No component named "${args.name}". Call search to find it.`,
    );
  }

  const name = itemName(item);
  const out: string[] = [`# ${item.title} (\`${name}\`)`, item.description, `Docs: ${siteUrl}${itemUrl(item)}`];
  out.push(`## Install\n\n${fence(`cargo hyuskui add ${name}`, "sh")}`);
  if (item.dependencies.length) out.push(`The CLI also adds what it depends on: ${item.dependencies.map((d) => `\`${componentSlug(d)}\``).join(", ")}.`);
  if (item.crates?.length) out.push(`It needs these crates in Cargo.toml, which \`cargo hyuskui add\` adds for you:\n\n${fence(cargoAdd(item.crates), "sh")}`);
  out.push(`Files: ${item.files.map((f) => `\`src/${f.path}\``).join(", ")}`);

  if (item.api?.length) {
    out.push("## API");
    for (const type of item.api) {
      const lines = [`### ${type.kind} ${type.name}`];
      if (type.description) lines.push(type.description);
      for (const v of type.variants) lines.push(`- \`${v.name}\`${v.description ? `: ${v.description}` : ""}`);
      for (const m of type.methods) lines.push(`- \`${m.signature}\`${m.description ? `: ${m.description}` : ""}`);
      out.push(lines.join("\n"));
    }
  }

  if (item.example) out.push(`## Example\n\n${fence(item.example)}`);
  if (item.examples?.length)
    out.push(
      `## More examples\n\nCall get_example with one of these names:\n\n${item.examples
        .map((e) => `- \`${componentSlug(item.name)}/${e.name}\` ${e.title}: ${e.description}`)
        .join("\n")}`,
    );

  if (args.include_source === true)
    out.push(`## Source\n\n${item.files.map((f) => `\`${f.path}\`\n\n${fence(f.content)}`).join("\n\n")}`);
  else out.push("Pass include_source: true for the full Rust source.");

  return text(out.join("\n\n"));
}

function getExample(args: Record<string, unknown>): ToolResult {
  const raw = args.name;
  if (typeof raw !== "string" || !raw.trim())
    return toolError("`name` is required: an AI or Crypto Elements pattern, a block, a chart, or `<component>/<example>`.");
  const wanted = normalize(raw);

  const ai = aiElements.find((e) => normalize(e.slug) === wanted || normalize(e.title) === wanted);
  const crypto = ai ? undefined : cryptoElements.find((e) => normalize(e.slug) === wanted || normalize(e.title) === wanted);
  const pattern = ai ?? crypto;
  if (pattern) {
    const isAi = ai !== undefined;
    const crates = crypto?.crates ?? [];
    const install = installFor(pattern.uses, pattern.icons);
    const out = [
      `# ${pattern.title} (${isAi ? "AI Elements" : "Crypto Elements"})`,
      pattern.description,
      `Docs: ${siteUrl}${isAi ? aiElementHref(pattern.slug) : cryptoElementHref(pattern.slug)}`,
    ];
    if (install) out.push(`## Install the components it uses\n\n${fence(install, "sh")}`);
    if (crates.length) out.push(`Crates (added by the command above): ${crates.map((c) => `\`${c}\``).join(", ")}`);
    out.push(
      `## Code\n\nSave as \`src/${isAi ? "ai" : "crypto"}/${pattern.name}.rs\` and adapt it; it is a starting point, not a library.\n\n${fence(pattern.code)}`,
    );
    return text(out.join("\n\n"));
  }

  const block = blocks.find((b) => normalize(b.id) === wanted || normalize(b.name) === wanted);
  if (block) {
    const uses = [...new Set([...block.code.matchAll(/^use crate::ui::(\w+)/gm)].map(([, ui]) => ui))].sort();
    const install = installFor(uses, /^use crate::icons/m.test(block.code));
    return text(
      [
        block.title === block.id ? `# ${block.id} (block)` : `# ${block.id}: ${block.title} (block)`,
        block.description,
        `Gallery: ${siteUrl}/blocks/${block.type}#${block.id}`,
        install ? `## Install the components it uses\n\n${fence(install, "sh")}` : "",
        `## Code\n\n${fence(block.code)}`,
      ]
        .filter(Boolean)
        .join("\n\n"),
    );
  }

  const chart = charts.find((c) => normalize(c.name) === wanted);
  if (chart)
    return text(
      [
        `# ${chart.title} (chart)`,
        chart.description,
        `Gallery: ${siteUrl}/charts/${chart.type}`,
        `## Install\n\n${fence("cargo hyuskui add chart", "sh")}`,
        `## Code\n\n${fence(chart.code)}`,
      ].join("\n\n"),
    );

  // `<component>/<example>`, e.g. `button/outline`.
  const slash = raw.lastIndexOf("/");
  if (slash > 0) {
    const item = findItem(raw.slice(0, slash));
    const example = item?.examples?.find((e) => normalize(e.name) === normalize(raw.slice(slash + 1)));
    if (item && example)
      return text(
        [
          `# ${item.title}: ${example.title}`,
          example.description,
          `## Install\n\n${fence(`cargo hyuskui add ${itemName(item)}`, "sh")}`,
          `## Code\n\n${fence(example.code)}`,
        ].join("\n\n"),
      );
  }

  if (findItem(raw)) return toolError(`"${raw}" is a component. Call get_component for its API and main example.`);
  return toolError(`No example named "${raw}". Call search to find it.`);
}

const tools = [
  {
    name: "search",
    title: "Search hyuskui",
    description:
      "Search hyuskui's components, iOS and Android components, AI Elements and Crypto Elements patterns, blocks and charts by name or purpose. Leave query empty to list everything of a kind.",
    inputSchema: {
      type: "object",
      properties: {
        query: { type: "string", description: "Words to match, e.g. \"date picker\", \"wallet send\", \"sidebar\"." },
        kind: { type: "string", enum: KINDS, description: "Only this kind of result." },
        limit: { type: "integer", minimum: 1, maximum: 200, description: "Most results to return. Default 25." },
      },
    },
    run: search,
  },
  {
    name: "get_component",
    title: "Get a component",
    description:
      "A component's install command, dependencies, API (types, builder methods, enum variants) and usage example. Works for desktop components (`data-table`), iOS components (`ios/sheet`), Android components (`android/bottom-sheet`) and libraries (`icons`).",
    inputSchema: {
      type: "object",
      properties: {
        name: { type: "string", description: "Component name, e.g. \"button\", \"data-table\", \"ios/sheet\"." },
        include_source: { type: "boolean", description: "Also return the full Rust source. Default false." },
      },
      required: ["name"],
    },
    run: getComponent,
  },
  {
    name: "get_example",
    title: "Get an example",
    description:
      "Full Rust source and install command for an AI Elements or Crypto Elements pattern (`prompt-input`, `swap-card`), a block (`sidebar-07`, `login-01`), a chart (`area_interactive`), or a component example (`button/outline`).",
    inputSchema: {
      type: "object",
      properties: { name: { type: "string", description: "Name from search results." } },
      required: ["name"],
    },
    run: getExample,
  },
  {
    name: "get_setup",
    title: "Set up hyuskui",
    description:
      "How to set up a GPUI project for hyuskui (the GPUI version, theme init), the CLI commands, component patterns, theming and the component index. Read once before writing hyuskui UI.",
    inputSchema: { type: "object", properties: {} },
    run: () => text(skill.replace(/^---[\s\S]*?---\s*/, "")),
  },
];

// ---------------------------------------------------------------------------------------------
// JSON-RPC

type JsonRpcId = string | number | null;
type JsonRpcResponse = { jsonrpc: "2.0"; id: JsonRpcId; result?: unknown; error?: { code: number; message: string } };

const ok = (id: JsonRpcId, result: unknown): JsonRpcResponse => ({ jsonrpc: "2.0", id, result });
const fail = (id: JsonRpcId, code: number, message: string): JsonRpcResponse => ({ jsonrpc: "2.0", id, error: { code, message } });

export const PARSE_ERROR = fail(null, -32700, "Parse error");

/** Handles one JSON-RPC message. Returns null for notifications, which get no reply. */
export function handleMessage(message: unknown): JsonRpcResponse | null {
  if (typeof message !== "object" || message === null || Array.isArray(message))
    return fail(null, -32600, "Invalid Request: expected one JSON-RPC object");
  const { jsonrpc, id, method, params } = message as Record<string, unknown>;
  const isRequest = "id" in message;
  if (jsonrpc !== "2.0" || typeof method !== "string") {
    // A response or error the client sent us (we never send requests) needs no answer.
    return isRequest && method !== undefined ? fail(null, -32600, "Invalid Request") : null;
  }
  if (!isRequest) return null;
  const rid = typeof id === "string" || typeof id === "number" ? id : null;
  const p = (typeof params === "object" && params !== null ? params : {}) as Record<string, unknown>;

  switch (method) {
    case "initialize": {
      const requested = typeof p.protocolVersion === "string" ? p.protocolVersion : "";
      return ok(rid, {
        protocolVersion: SUPPORTED_VERSIONS.includes(requested) ? requested : SUPPORTED_VERSIONS[0],
        capabilities: { tools: { listChanged: false } },
        serverInfo: { name: "hyuskui", title: "hyuskui", version: SERVER_VERSION, websiteUrl: siteUrl },
        instructions: INSTRUCTIONS,
      });
    }
    case "ping":
      return ok(rid, {});
    case "tools/list":
      return ok(rid, {
        tools: tools.map(({ name, title, description, inputSchema }) => ({
          name,
          title,
          description,
          inputSchema,
          annotations: { title, readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
        })),
      });
    case "tools/call": {
      const tool = tools.find((t) => t.name === p.name);
      if (!tool) return fail(rid, -32602, `Unknown tool: ${String(p.name)}`);
      const args = (typeof p.arguments === "object" && p.arguments !== null ? p.arguments : {}) as Record<string, unknown>;
      return ok(rid, tool.run(args));
    }
    case "resources/list":
      return ok(rid, { resources: [] });
    case "resources/templates/list":
      return ok(rid, { resourceTemplates: [] });
    case "prompts/list":
      return ok(rid, { prompts: [] });
    default:
      return fail(rid, -32601, `Method not found: ${method}`);
  }
}
