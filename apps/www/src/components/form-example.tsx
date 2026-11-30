import { registry } from "@/__registry__";
import { CodeBlock } from "@/components/code-block";
import { ComponentPreview } from "@/components/component-preview";
import { GpuiPreview } from "@/components/gpui-preview";
import type { RegistryItem } from "@/lib/registry-types";

/** The `form` registry item: its main demo and every example under registry/examples/form/. */
export const formItem: RegistryItem = (() => {
  const item = registry.find((entry) => entry.name === "form");
  if (!item) throw new Error("registry has no `form` item; run scripts/build-registry.mjs");
  return item;
})();

/** The Bug Report demo (registry/examples/form_demo.rs), shown live with its source. */
export function FormDemo() {
  return (
    <ComponentPreview
      preview={<GpuiPreview name="form" height={formItem.height} />}
      code={<CodeBlock code={formItem.example ?? ""} className="rounded-none border-0" />}
    />
  );
}

/** One of registry/examples/form/<name>.rs, shown live with its source. */
export function FormExample({ name }: { name: string }) {
  const example = formItem.examples?.find((entry) => entry.name === name);
  if (!example) throw new Error(`no form example named ${name}`);
  return (
    <ComponentPreview
      preview={<GpuiPreview name={`form/${name}`} height={example.height} />}
      code={<CodeBlock code={example.code} className="rounded-none border-0" />}
    />
  );
}

/**
 * Lines of `source` from the first line starting with `from` up to, not including, the first
 * later line starting with `to` (or the end). Docs snippets are cut from the real demo so they
 * can't drift from the API.
 */
export function excerpt(source: string, from: string, to?: string) {
  const lines = source.split("\n");
  const start = lines.findIndex((line) => line.trimStart().startsWith(from));
  if (start < 0) throw new Error(`excerpt: no line starting with ${from}`);
  const end = to ? lines.findIndex((line, ix) => ix > start && line.trimStart().startsWith(to)) : -1;
  const picked = lines.slice(start, end < 0 ? undefined : end);
  const indent = Math.min(...picked.filter((line) => line.trim()).map((line) => line.length - line.trimStart().length));
  return picked
    .map((line) => line.slice(indent))
    .join("\n")
    .trimEnd();
}
