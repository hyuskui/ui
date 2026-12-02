import { cacheLife } from "next/cache";
import { Suspense } from "react";

import { GitHubIcon } from "@/components/github-icon";
import { siteConfig } from "@/lib/utils";

const className =
  "inline-flex h-8 items-center justify-center gap-1.5 rounded-md px-2 text-muted-foreground transition-colors hover:bg-accent hover:text-foreground";

/** The header's GitHub link with the repo's star count, like shadcn's. */
export function GitHubLink() {
  return (
    <Suspense fallback={<Link />}>
      <LinkWithStars />
    </Suspense>
  );
}

async function LinkWithStars() {
  return <Link stars={await stars()} />;
}

function Link({ stars }: { stars?: number | null }) {
  return (
    <a
      href={siteConfig.github}
      target="_blank"
      rel="noreferrer"
      aria-label={stars == null ? "GitHub" : `Star hyuskui on GitHub, ${stars} stars`}
      className={className}
    >
      <GitHubIcon className="size-4" />
      {stars != null && <span className="text-xs tabular-nums">{formatStars(stars)}</span>}
    </a>
  );
}

/** The star count from GitHub's API, refreshed hourly; null if GitHub doesn't answer. */
async function stars(): Promise<number | null> {
  "use cache";
  cacheLife("hours");
  try {
    const repo = new URL(siteConfig.github).pathname.slice(1);
    const response = await fetch(`https://api.github.com/repos/${repo}`, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!response.ok) return null;
    const data: { stargazers_count?: unknown } = await response.json();
    return typeof data.stargazers_count === "number" ? data.stargazers_count : null;
  } catch {
    return null;
  }
}

/** 950, 1.2k, 12k: shadcn's compact count. */
function formatStars(count: number) {
  if (count < 1000) return String(count);
  const thousands = count / 1000;
  return `${thousands < 10 ? thousands.toFixed(1).replace(/\.0$/, "") : Math.round(thousands)}k`;
}
