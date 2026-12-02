import { Star } from "lucide-react";
import { cacheLife } from "next/cache";
import { Suspense } from "react";

import { GitHubIcon } from "@/components/github-icon";
import { siteConfig } from "@/lib/utils";

const className =
  "inline-flex h-8 items-center justify-center gap-1.5 rounded-md border px-2.5 text-sm font-medium text-foreground shadow-xs transition-colors hover:bg-accent";

/** The header's "Star on GitHub" button with the repo's star count, asking visitors to star it. */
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
      aria-label={stars == null ? "Star hyuskui on GitHub" : `Star hyuskui on GitHub, ${stars} stars`}
      className={className}
    >
      <GitHubIcon className="size-4" />
      <span className="hidden sm:inline">Star on GitHub</span>
      {stars != null && (
        <span className="flex items-center gap-1 border-l pl-1.5 text-xs text-muted-foreground tabular-nums">
          <Star className="size-3 fill-current" />
          {formatStars(stars)}
        </span>
      )}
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
