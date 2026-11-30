import type { Metadata } from "next";

export const siteUrl = "https://ui.hyuskui.com";
export const siteName = "hyuskui/ui";
export const headline = "Native components for GPUI";
export const tagline =
  "Well-designed components for GPUI, the GPU-accelerated Rust UI framework. Copy them into your app with cargo hyuskui and make them your own.";

/** The generated share image for a page, like ui.shadcn.com/og?title=…&description=…. */
export function ogImageUrl(title: string, description: string) {
  const params = new URLSearchParams({ title, description });
  return `/og?${params.toString()}`;
}

/** Title, description and share-card tags for one page. */
export function pageMetadata({
  title,
  description,
  path,
  imageTitle = title,
}: {
  title: string;
  description: string;
  path: string;
  imageTitle?: string;
}): Metadata {
  const fullTitle = `${siteName} - ${title}`;
  const image = { url: ogImageUrl(imageTitle, description), width: 1200, height: 630, alt: imageTitle };
  return {
    title: { absolute: fullTitle },
    description,
    openGraph: { title: fullTitle, description, url: path, siteName, type: "website", images: [image] },
    twitter: { card: "summary_large_image", title: fullTitle, description, images: [image.url] },
  };
}
