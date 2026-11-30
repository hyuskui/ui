import { blocks } from "@/__registry__/blocks";
import { blockFiles } from "@/lib/block-files";
import { highlight } from "@/lib/highlight";

/**
 * One block's files with highlighted HTML, fetched when its Code tab opens. Inlining all of
 * them put /blocks/sidebar over Vercel's 20 MB page limit, since every sidebar block repeats
 * the same component files.
 */
export function generateStaticParams() {
  return blocks.map((block) => ({ name: block.name }));
}

export async function GET(
  _request: Request,
  { params }: RouteContext<"/blocks/code/[name]">,
) {
  const { name } = await params;
  const block = blocks.find((b) => b.name === name);
  if (!block) return new Response("Not found", { status: 404 });
  const files = await Promise.all(
    blockFiles(block).map(async (file) => ({
      ...file,
      html: file.url ? "" : await highlight(file.code.trimEnd(), "rust"),
    })),
  );
  return Response.json({ files });
}
