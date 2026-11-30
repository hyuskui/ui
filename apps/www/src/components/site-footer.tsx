import { siteConfig } from "@/lib/utils";

export function SiteFooter() {
  return (
    <footer className="border-t py-6 text-sm text-muted-foreground">
      <div className="mx-auto flex max-w-screen-2xl flex-col gap-2 px-4 md:flex-row md:items-center md:justify-between md:px-8">
        <p>
          Built for{" "}
          <a href="https://github.com/zed-industries/zed/tree/main/crates/gpui" className="underline underline-offset-4 hover:text-foreground">
            GPUI
          </a>
          . Source on{" "}
          <a href={siteConfig.github} className="underline underline-offset-4 hover:text-foreground">
            GitHub
          </a>
          .
        </p>
        <p>MIT licensed. Pre-release: APIs may change.</p>
      </div>
    </footer>
  );
}
