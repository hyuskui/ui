import { readFileSync } from "node:fs";
import { join } from "node:path";

import type { NextConfig } from "next";

// Component pages use dashes (input-otp) like ui.shadcn.com; keep the old underscore URLs working.
const registryNames: string[] = JSON.parse(
  readFileSync(join(__dirname, "../../registry/registry.json"), "utf8"),
).items.map((item: { name: string }) => item.name);

const nextConfig: NextConfig = {
  /* config options here */
  cacheComponents: true,
  async redirects() {
    return [
      ...registryNames
        .filter((name) => name.includes("_"))
        .map((name) => ({
          source: `/docs/components/${name}`,
          destination: `/docs/components/${name.replaceAll("_", "-")}`,
          permanent: true,
        })),
      // Hot reload is part of the CLI docs now.
      { source: "/docs/hot-reload", destination: "/docs/cli#hot-reload", permanent: true },
      // Onchain's docs moved to Crypto Elements.
      { source: "/docs/components/onchain", destination: "/docs/crypto-elements/onchain", permanent: true },
      // Links on tags written by the NFC demo. The gallery opens them itself where it's installed
      // (see public/.well-known/apple-app-site-association); anywhere else they land on the docs.
      { source: "/nfc/:path*", destination: "/docs/components/nfc", permanent: false },
    ];
  },
  async headers() {
    return [
      {
        // Apple reads this file as JSON; it has no extension to say so.
        source: "/.well-known/apple-app-site-association",
        headers: [{ key: "Content-Type", value: "application/json" }],
      },
    ];
  },
  partialPrefetching: true,
  experimental: {
    // The persisted build cache kept corrupting here ("ModuleGraph::from_graphs_inner was canceled"),
    // failing every later build until deleted. Builds are fast enough without it.
    turbopackFileSystemCacheForBuild: false,
  },
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
};

export default nextConfig;
