import { registry } from "@/__registry__";
import type { Block } from "@/lib/blocks";

/**
 * One file in a block's code view, at the path it takes in your project. Binary assets such as
 * images have no code: `url` is where the site serves the file for viewing and download.
 */
export type BlockFile = { path: string; code: string; url?: string };

/**
 * The files a block needs, as ui.shadcn.com/blocks lists them: the block itself, then every
 * component it imports from `crate::ui` and the theme, at the paths the CLI writes them to.
 */
export function blockFiles(block: Block): BlockFile[] {
  const files: BlockFile[] = [
    { path: `src/blocks/${block.name}.rs`, code: block.code },
  ];
  // Assets the block embeds with include_bytes!, which sit next to it in your project.
  for (const [, asset] of block.code.matchAll(/include_bytes!\("([^"]+)"\)/g)) {
    files.push({
      path: `src/blocks/${asset}`,
      code: "",
      url: `/r/blocks/${asset}`,
    });
  }
  const used = new Set(
    [...block.code.matchAll(/crate::ui::(\w+)/g)].map((m) => m[1]),
  );
  if (/crate::theme\b/.test(block.code)) used.add("theme");
  for (const item of registry) {
    if (!used.has(item.name)) continue;
    for (const file of item.files)
      files.push({ path: `src/${file.path}`, code: file.content });
  }
  return files;
}
