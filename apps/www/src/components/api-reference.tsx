import { Code, H2, H3, P } from "@/components/docs-page";
import type { ApiType } from "@/lib/registry-types";

/** Turns `code` spans in a doc sentence into <Code>. */
export function renderInlineCode(text: string) {
  return text.split(/(`[^`]+`)/).map((part, ix) =>
    part.startsWith("`") && part.endsWith("`") ? <Code key={ix}>{part.slice(1, -1)}</Code> : part,
  );
}

/** `size(mut self, size: impl Into<AvatarSize>) -> Self` reads as `.size(size: impl Into<AvatarSize>)`. */
function methodLabel(typeName: string, signature: string) {
  const builder = signature.match(/^(\w+)\(mut self(?:, )?(.*)\) -> Self$/);
  if (builder) return `.${builder[1]}(${builder[2]})`;
  const method = signature.match(/^(\w+)\(&(?:mut )?self(?:, )?(.*)\)(.*)$/);
  if (method) return `.${method[1]}(${method[2]})${method[3]}`;
  return `${typeName}::${signature}`;
}

function ApiTable({ type }: { type: ApiType }) {
  const rows =
    type.kind === "enum"
      ? type.variants.map((v) => ({ key: v.name, label: `${type.name}::${v.name}`, description: v.description }))
      : type.methods.map((m) => ({ key: m.name, label: methodLabel(type.name, m.signature), description: m.description }));
  return (
    <div className="divide-y rounded-lg border text-sm">
      <div className="bg-muted/50 px-4 py-2.5 font-medium">{type.kind === "enum" ? "Variant" : "Method"}</div>
      {rows.map((row) => (
        <div key={row.key} className="flex flex-col gap-1 px-4 py-3">
          <code className="font-mono text-xs break-words">{row.label}</code>
          {row.description && <p className="text-muted-foreground">{renderInlineCode(row.description)}</p>}
        </div>
      ))}
    </div>
  );
}

/** A component's public types and methods, as the components' pages list them. */
export function ApiReference({ api }: { api?: ApiType[] }) {
  if (!api || api.length === 0) return null;
  return (
    <>
      <H2>API Reference</H2>
      {api.map((type) => (
        <section key={type.name} className="flex flex-col gap-3">
          <H3>{type.name}</H3>
          {type.description && <P>{renderInlineCode(type.description)}</P>}
          <ApiTable type={type} />
        </section>
      ))}
    </>
  );
}
