"use client";

import { Star } from "lucide-react";
import { useEffect, useState } from "react";

import { GitHubIcon } from "@/components/github-icon";
import { cn, siteConfig } from "@/lib/utils";

const KEY = "hyuskui:github-stars";

/**
 * hyuskui/ui's star count, fetched in the visitor's browser. Fetched at build time it came from
 * Vercel's shared IPs, which GitHub's unauthenticated limit often refuses. Kept for the session,
 * so moving between pages doesn't ask again. Null until it arrives or if GitHub doesn't answer.
 */
export function useGitHubStars() {
  const [stars, setStars] = useState<number | null>(null);
  useEffect(() => {
    let cancelled = false;
    const cached = (() => {
      try {
        return sessionStorage.getItem(KEY);
      } catch {
        return null;
      }
    })();
    if (cached !== null && cached !== "") {
      queueMicrotask(() => !cancelled && setStars(Number(cached)));
      return () => {
        cancelled = true;
      };
    }
    const repo = new URL(siteConfig.github).pathname.slice(1);
    fetch(`https://api.github.com/repos/${repo}`, { headers: { Accept: "application/vnd.github+json" } })
      .then((response) => (response.ok ? response.json() : null))
      .then((data: { stargazers_count?: unknown } | null) => {
        const count = typeof data?.stargazers_count === "number" ? data.stargazers_count : null;
        if (count === null || cancelled) return;
        try {
          sessionStorage.setItem(KEY, String(count));
        } catch {}
        setStars(count);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);
  return stars;
}

/** 950, 1.2k, 12k: shadcn's compact count. */
export function formatStars(count: number) {
  if (count < 1000) return String(count);
  const thousands = count / 1000;
  return `${thousands < 10 ? thousands.toFixed(1).replace(/\.0$/, "") : Math.round(thousands)}k`;
}

/** The homepage's "Star on GitHub" button, with the star count once it arrives. */
export function StarOnGitHub({ className }: { className?: string }) {
  const stars = useGitHubStars();
  return (
    <a
      href={siteConfig.github}
      target="_blank"
      rel="noreferrer"
      aria-label={stars == null ? "Star hyuskui on GitHub" : `Star hyuskui on GitHub, ${stars} stars`}
      className={cn(
        "inline-flex h-10 items-center gap-2 rounded-lg border px-4 text-sm font-medium transition-colors hover:bg-accent",
        className,
      )}
    >
      <GitHubIcon className="size-4" />
      Star on GitHub
      {stars != null && (
        <span className="ml-0.5 flex items-center gap-1 border-l pl-2.5 text-muted-foreground tabular-nums">
          <Star className="size-3.5 fill-current" />
          {formatStars(stars)}
        </span>
      )}
    </a>
  );
}

/** The header's GitHub link: the icon and the star count, like shadcn's. */
export function GitHubHeaderLink() {
  const stars = useGitHubStars();
  return (
    <a
      href={siteConfig.github}
      target="_blank"
      rel="noreferrer"
      aria-label={stars == null ? "GitHub" : `Star hyuskui on GitHub, ${stars} stars`}
      className="inline-flex h-8 items-center justify-center gap-1.5 rounded-md px-2 text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
    >
      <GitHubIcon className="size-4" />
      {stars != null && <span className="text-xs tabular-nums">{formatStars(stars)}</span>}
    </a>
  );
}
