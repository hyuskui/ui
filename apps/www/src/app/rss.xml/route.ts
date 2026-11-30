import { changelog, entryHeading } from "@/lib/changelog";
import { siteUrl } from "@/lib/metadata";

function escape(text: string) {
  return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

function slug(text: string) {
  return text.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
}

export function GET() {
  const items = changelog
    .map((entry) => {
      const heading = entryHeading(entry);
      const link = `${siteUrl}/docs/changelog#${slug(heading)}`;
      return `    <item>
      <title>${escape(heading)}</title>
      <link>${link}</link>
      <guid isPermaLink="true">${link}</guid>
      <pubDate>${new Date(`${entry.date}T00:00:00Z`).toUTCString()}</pubDate>
      <description>${escape(entry.summary)}</description>
    </item>`;
    })
    .join("\n");

  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>hyuskui/ui changelog</title>
    <link>${siteUrl}/docs/changelog</link>
    <description>Latest updates and announcements.</description>
    <language>en</language>
${items}
  </channel>
</rss>
`;
  return new Response(xml, { headers: { "Content-Type": "application/rss+xml; charset=utf-8" } });
}
