import type { Metadata } from "next";
import { Suspense } from "react";

import { Creator } from "@/components/creator";
import { fonts } from "@/lib/create";
import { pageMetadata } from "@/lib/metadata";

export const metadata: Metadata = pageMetadata({
  title: "Create",
  description: "Build your own hyuskui theme. Pick a base color, accent, chart colors, radius and font, and get the theme.rs.",
  path: "/create",
});

/** The picker shows each font in itself, so the page loads the same files the preview gets. */
const fontFaces = fonts
  .flatMap((font) =>
    font.files.map((file) => {
      const weight = file.split("-").at(-1);
      return `@font-face{font-family:"${font.family}";font-weight:${weight};font-display:swap;src:url(/fonts/${file}.ttf) format("truetype")}`;
    }),
  )
  .join("");

export default function CreatePage() {
  return (
    <>
      <style>{fontFaces}</style>
      <h1 className="sr-only">Create</h1>
      {/* Creator reads the URL with useSearchParams, which needs a Suspense boundary to stay static. */}
      <Suspense>
        <Creator />
      </Suspense>
    </>
  );
}
