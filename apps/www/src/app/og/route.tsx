import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { ImageResponse } from "next/og";

import { headline, tagline } from "@/lib/metadata";

const fonts = Promise.all([
  readFile(join(process.cwd(), "assets/fonts/Geist-Regular.ttf")),
  readFile(join(process.cwd(), "assets/fonts/Geist-SemiBold.ttf")),
]);

const LINE = "1px solid #2a2a2a";

/** 1200x630 share card: black, framed by hairlines, title and description at left, mark at bottom right. */
export async function GET(request: Request) {
  const { searchParams } = new URL(request.url);
  const title = (searchParams.get("title") || headline).slice(0, 90);
  const description = (searchParams.get("description") || tagline).slice(0, 200);
  const [regular, semibold] = await fonts;

  return new ImageResponse(
    (
      <div style={{ width: "100%", height: "100%", display: "flex", position: "relative", background: "#000" }}>
        <div style={{ position: "absolute", left: 64, top: 0, bottom: 0, borderLeft: LINE }} />
        <div style={{ position: "absolute", right: 64, top: 0, bottom: 0, borderLeft: LINE }} />
        <div style={{ position: "absolute", top: 64, left: 0, right: 0, borderTop: LINE }} />
        <div style={{ position: "absolute", bottom: 64, left: 0, right: 0, borderTop: LINE }} />

        <div
          style={{
            position: "absolute",
            left: 128,
            top: 132,
            width: 800,
            display: "flex",
            flexDirection: "column",
            gap: 20,
          }}
        >
          <div style={{ fontFamily: "Geist", fontWeight: 600, fontSize: 68, lineHeight: 1.1, letterSpacing: -2, color: "#fff" }}>
            {title}
          </div>
          <div style={{ fontFamily: "Geist", fontWeight: 400, fontSize: 34, lineHeight: 1.5, color: "#a1a1aa" }}>
            {description}
          </div>
        </div>

        <svg
          width="52"
          height="52"
          viewBox="0 0 32 32"
          style={{ position: "absolute", right: 104, bottom: 100 }}
        >
          <path d="M16 2.5 27.7 9.25v13.5L16 29.5 4.3 22.75V9.25Z" fill="none" stroke="#fff" strokeWidth="2.5" strokeLinejoin="round" />
          <path d="M16 10.5 20.8 13.25v5.5L16 21.5l-4.8-2.75v-5.5Z" fill="#ef6a2e" />
        </svg>
      </div>
    ),
    {
      width: 1200,
      height: 630,
      fonts: [
        { name: "Geist", data: regular, weight: 400, style: "normal" },
        { name: "Geist", data: semibold, weight: 600, style: "normal" },
      ],
      headers: { "Cache-Control": "public, max-age=86400, s-maxage=31536000, immutable" },
    },
  );
}
