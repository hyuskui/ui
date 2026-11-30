import { codeToHtml } from "shiki";

import { CopyButton } from "@/components/copy-button";
import { cn } from "@/lib/utils";

async function highlight(code: string, lang: string) {
  "use cache";
  return codeToHtml(code, {
    lang,
    themes: { light: "github-light", dark: "github-dark-default" },
    defaultColor: "light",
  });
}

export async function CodeBlock({
  code,
  lang = "rust",
  title,
  className,
}: {
  code: string;
  lang?: string;
  title?: string;
  className?: string;
}) {
  const html = await highlight(code.trimEnd(), lang);
  return (
    <figure className={cn("overflow-hidden rounded-lg border bg-code", className)}>
      {title && (
        <figcaption className="flex h-10 items-center justify-between border-b px-4 font-mono text-xs text-muted-foreground">
          {title}
          <CopyButton value={code} />
        </figcaption>
      )}
      <div className="relative">
        {!title && <CopyButton value={code} className="absolute top-2 right-2" />}
        <div
          className="max-h-[480px] overflow-auto p-4 font-mono text-[13px] leading-relaxed"
          dangerouslySetInnerHTML={{ __html: html }}
        />
      </div>
    </figure>
  );
}

export function InlineCommand({ command }: { command: string }) {
  return (
    <div className="flex items-center justify-between gap-4 rounded-lg border bg-code py-2 pr-2 pl-4 font-mono text-sm">
      <span className="truncate">
        <span className="text-muted-foreground select-none">$ </span>
        {command}
      </span>
      <CopyButton value={command} />
    </div>
  );
}
