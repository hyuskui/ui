import { readFile } from "node:fs/promises";
import { join } from "node:path";

import { ImageResponse } from "next/og";

import { STAR_PATH } from "@/components/logo";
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
          {/* Clamped so long page descriptions stay clear of the button below. */}
          <div
            style={{
              display: "block",
              lineClamp: 3,
              fontFamily: "Geist",
              fontWeight: 400,
              fontSize: 34,
              lineHeight: 1.5,
              color: "#a1a1aa",
            }}
          >
            {description}
          </div>
        </div>

        {/* Call to action, vertically centred on the mark at the right. */}
        <div style={{ position: "absolute", left: 128, bottom: 102, display: "flex", alignItems: "center", gap: 20 }}>
          <div
            style={{
              display: "flex",
              height: 48,
              padding: "0 24px",
              alignItems: "center",
              borderRadius: 10,
              background: "#fff",
              color: "#000",
              fontFamily: "Geist",
              fontWeight: 600,
              fontSize: 24,
            }}
          >
            Browse components →
          </div>
          <div style={{ fontFamily: "Geist", fontWeight: 400, fontSize: 24, color: "#71717a" }}>ui.hyuskui.com</div>
        </div>

        <svg width="56" height="56" viewBox="136 136 982 982" style={{ position: "absolute", right: 100, bottom: 98 }}>
          <path d={STAR_PATH} fill="#fff" />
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
