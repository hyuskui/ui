import { GitHubIcon } from "@/components/github-icon";
import { siteConfig } from "@/lib/utils";

/** A quiet line under an install command asking for a star on GitHub. */
export function StarNote() {
  return (
    <p className="flex items-center gap-2 text-sm text-muted-foreground">
      <GitHubIcon className="size-3.5 shrink-0" />
      <span>
        Like hyuskui?{" "}
        <a
          href={siteConfig.github}
          target="_blank"
          rel="noreferrer"
          className="font-medium text-foreground underline underline-offset-4"
        >
          Star it on GitHub
        </a>
        .
      </span>
    </p>
  );
}
