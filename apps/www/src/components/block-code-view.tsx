"use client";

import { ChevronRight, Download, File, FileImage, Folder } from "lucide-react";
import { useEffect, useMemo, useState } from "react";

import { CopyButton } from "@/components/copy-button";
import { cn } from "@/lib/utils";

/** A block's file with its highlighted HTML, rendered on the server. Images carry a `url` instead. */
export type HighlightedFile = {
  path: string;
  code: string;
  html: string;
  url?: string;
};

type TreeNode = {
  name: string;
  path: string;
  children: TreeNode[];
  file?: HighlightedFile;
};

/** Folders first, then files, each alphabetical, like an editor's file tree. */
function buildTree(files: HighlightedFile[]): TreeNode[] {
  const root: TreeNode = { name: "", path: "", children: [] };
  for (const file of files) {
    const parts = file.path.split("/");
    let node = root;
    parts.forEach((part, ix) => {
      const path = parts.slice(0, ix + 1).join("/");
      let child = node.children.find((c) => c.name === part);
      if (!child) {
        child = { name: part, path, children: [] };
        node.children.push(child);
      }
      if (ix === parts.length - 1) child.file = file;
      node = child;
    });
  }
  const sort = (nodes: TreeNode[]) => {
    nodes.sort(
      (a, b) =>
        Number(Boolean(a.file)) - Number(Boolean(b.file)) ||
        a.name.localeCompare(b.name),
    );
    nodes.forEach((n) => sort(n.children));
  };
  sort(root.children);
  return root.children;
}

/**
 * The code half of a block, as on ui.shadcn.com/blocks: a "Files" tree on the left and the
 * selected file on the right, with its path, a copy button and line numbers. The files load
 * from /blocks/code/<name> when the Code tab first opens.
 */
export function BlockCodeView({
  name,
  height,
}: {
  name: string;
  height: number;
}) {
  const [files, setFiles] = useState<HighlightedFile[] | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    let live = true;
    fetch(`/blocks/code/${encodeURIComponent(name)}`)
      .then((res) => (res.ok ? res.json() : Promise.reject(res.status)))
      .then(
        (data: { files: HighlightedFile[] }) => live && setFiles(data.files),
      )
      .catch(() => live && setFailed(true));
    return () => {
      live = false;
    };
  }, [name]);

  if (!files) {
    return (
      <div
        className="flex items-center justify-center bg-code text-sm text-muted-foreground"
        style={{ height }}
      >
        {failed ? "Couldn't load the code." : "Loading code…"}
      </div>
    );
  }
  return <FileView files={files} height={height} />;
}

function FileView({
  files,
  height,
}: {
  files: HighlightedFile[];
  height: number;
}) {
  const tree = useMemo(() => buildTree(files), [files]);
  const [selected, setSelected] = useState(files[0]?.path);
  const [closed, setClosed] = useState<Set<string>>(new Set());
  const file = files.find((f) => f.path === selected) ?? files[0];

  const toggle = (path: string) =>
    setClosed((prev) => {
      const next = new Set(prev);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });

  const renderNodes = (nodes: TreeNode[], depth: number): React.ReactNode =>
    nodes.map((node) => {
      const indent = { paddingLeft: `${0.75 + depth * 1.25}rem` };
      if (node.file) {
        const active = node.path === file?.path;
        return (
          <li key={node.path}>
            <button
              type="button"
              aria-current={active ? "true" : undefined}
              onClick={() => setSelected(node.path)}
              style={indent}
              className={cn(
                "flex h-8 w-full items-center gap-2 pr-3 text-left transition-colors",
                active
                  ? "bg-muted text-foreground"
                  : "text-foreground/80 hover:bg-muted/60 hover:text-foreground",
              )}
            >
              <span className="size-4 flex-none" />
              {node.file.url ? (
                <FileImage className="size-4 flex-none" />
              ) : (
                <File className="size-4 flex-none" />
              )}
              <span className="truncate">{node.name}</span>
            </button>
          </li>
        );
      }
      const open = !closed.has(node.path);
      return (
        <li key={node.path}>
          <button
            type="button"
            aria-expanded={open}
            onClick={() => toggle(node.path)}
            style={indent}
            className="flex h-8 w-full items-center gap-2 pr-3 text-left text-foreground/80 transition-colors hover:bg-muted/60 hover:text-foreground"
          >
            <ChevronRight
              className={cn(
                "size-4 flex-none transition-transform duration-150",
                open && "rotate-90",
              )}
            />
            <Folder className="size-4 flex-none" />
            <span className="truncate">{node.name}</span>
          </button>
          {open && <ul>{renderNodes(node.children, depth + 1)}</ul>}
        </li>
      );
    });

  if (!file) return null;
  return (
    <div className="flex bg-code text-sm" style={{ height }}>
      <div className="hidden w-64 flex-none flex-col border-r md:flex">
        <div className="flex h-12 flex-none items-center border-b px-4 font-medium text-muted-foreground">
          Files
        </div>
        <ul className="flex-1 overflow-y-auto py-1">{renderNodes(tree, 0)}</ul>
      </div>
      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex h-12 flex-none items-center gap-2 border-b pr-2 pl-4 text-muted-foreground">
          <span className="flex h-4 flex-none items-center rounded-[3px] bg-muted-foreground px-[3px] font-mono text-[9px] leading-none font-bold text-code uppercase">
            {file.url ? file.path.split(".").pop() : "RS"}
          </span>
          <span className="truncate font-mono text-[13px]">{file.path}</span>
          {file.url ? (
            <a
              href={file.url}
              download
              aria-label={`Download ${file.path}`}
              title="Download"
              className="ml-auto inline-flex size-7 items-center justify-center rounded-md transition-colors hover:bg-accent hover:text-foreground"
            >
              <Download className="size-3.5" />
            </a>
          ) : (
            <CopyButton value={file.code} className="ml-auto" />
          )}
        </div>
        {file.url ? (
          <div className="flex min-h-0 flex-1 items-center justify-center p-6">
            {/* eslint-disable-next-line @next/next/no-img-element -- a raw asset shown as-is, like an editor's image viewer */}
            <img
              src={file.url}
              alt={file.path}
              className="max-h-full max-w-full rounded-md object-contain"
            />
          </div>
        ) : (
          <div
            className={cn(
              "min-h-0 flex-1 overflow-auto py-4 pr-4 font-mono text-[13px] leading-6",
              // Line numbers: a counter on each Shiki line, kept out of selections and copies.
              "[&_code]:[counter-reset:line]",
              "[&_.line]:before:inline-block [&_.line]:before:w-8 [&_.line]:before:mr-6 [&_.line]:before:text-right",
              "[&_.line]:before:text-muted-foreground [&_.line]:before:select-none",
              "[&_.line]:before:[counter-increment:line] [&_.line]:before:content-[counter(line)]",
            )}
            dangerouslySetInnerHTML={{ __html: file.html }}
          />
        )}
      </div>
    </div>
  );
}
