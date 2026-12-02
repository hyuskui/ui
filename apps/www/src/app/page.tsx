import { ArrowRight, Copy, Cpu, Palette, Terminal } from "lucide-react";
import Link from "next/link";

import { registry } from "@/__registry__";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { GitHubIcon } from "@/components/github-icon";
import { Showcase } from "@/components/showcase";
import { isComponentPage } from "@/lib/registry-types";
import { siteConfig } from "@/lib/utils";

const features = [
  {
    icon: Copy,
    title: "You own the code",
    body: "Components are copied into your project as plain Rust. No crate to upgrade, no styles to override.",
  },
  {
    icon: Cpu,
    title: "GPU-native",
    body: "Built on GPUI, so every frame is drawn on the GPU through Metal, Vulkan or DirectX.",
  },
  {
    icon: Palette,
    title: "One theme",
    body: "Every color and radius comes from a single Theme global. Ship light, dark, or your brand.",
  },
  {
    icon: Terminal,
    title: "Works with cargo",
    body: "cargo hyuskui add button card copies files and wires up mod.rs.",
  },
];

const snippet = `Button::new("deploy", "Deploy")
    .variant(ButtonVariant::Default)
    .on_click(|_, _, cx| deploy(cx))`;

export default function Home() {
  const count = registry.filter(isComponentPage).length;

  return (
    <main>
      <section className="relative overflow-hidden border-b">
        <div className="pointer-events-none absolute inset-0 [background-image:linear-gradient(to_right,var(--border)_1px,transparent_1px),linear-gradient(to_bottom,var(--border)_1px,transparent_1px)] [background-size:48px_48px] [mask-image:radial-gradient(ellipse_at_top,black_20%,transparent_70%)] opacity-60" />
        <div className="relative mx-auto flex max-w-4xl flex-col items-center gap-6 px-4 pt-20 pb-16 text-center md:pt-28">
          <Link
            href="/docs"
            className="inline-flex items-center gap-2 rounded-full border bg-background px-3 py-1 text-xs text-muted-foreground transition-colors hover:text-foreground"
          >
            <span className="size-1.5 rounded-full bg-ember" />
            Pre-release · {count} components
            <ArrowRight className="size-3" />
          </Link>
          <h1 className="text-4xl font-semibold tracking-tight text-balance md:text-6xl">
            Components for GPUI,
            <br />
            <span className="text-muted-foreground">yours to own.</span>
          </h1>
          <p className="max-w-2xl text-lg text-balance text-muted-foreground">
            A set of well-designed components for building native Rust apps with GPUI. Copy them into your
            project, read every line, and make them your own.
          </p>
          <div className="flex flex-wrap items-center justify-center gap-3">
            <Link
              href="/docs/installation"
              className="inline-flex h-10 items-center gap-2 rounded-lg bg-primary px-5 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90"
            >
              Get started <ArrowRight className="size-4" />
            </Link>
            <Link
              href="/docs/components"
              className="inline-flex h-10 items-center rounded-lg border bg-background px-5 text-sm font-medium transition-colors hover:bg-accent"
            >
              Browse components
            </Link>
            <a
              href={siteConfig.github}
              target="_blank"
              rel="noreferrer"
              className="inline-flex h-10 items-center gap-2 rounded-lg px-4 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground"
            >
              <GitHubIcon className="size-4" /> GitHub
            </a>
          </div>
        </div>
      </section>

      <section className="mx-auto max-w-6xl px-4 py-16 md:px-8">
        <div className="rounded-2xl border bg-muted/40 p-3 md:p-4">
          <div className="mb-3 flex items-center gap-1.5 px-1">
            <span className="size-3 rounded-full bg-[#ff5f57]" />
            <span className="size-3 rounded-full bg-[#febc2e]" />
            <span className="size-3 rounded-full bg-[#28c840]" />
            <span className="ml-3 font-mono text-xs text-muted-foreground">my-app: native window</span>
          </div>
          <Showcase />
        </div>
        <p className="mt-3 text-center text-xs text-muted-foreground">
          Web replica. In your app these render natively through GPUI.
        </p>
      </section>

      <section className="border-y bg-muted/30">
        <div className="mx-auto grid max-w-6xl gap-10 px-4 py-16 md:grid-cols-2 md:items-center md:px-8">
          <div className="flex flex-col gap-4">
            <h2 className="text-3xl font-semibold tracking-tight">Styled like Tailwind. Compiled like Rust.</h2>
            <p className="text-muted-foreground">
              GPUI&apos;s builder API reads like utility classes: <code className="font-mono text-sm">.flex()</code>,{" "}
              <code className="font-mono text-sm">.gap_2()</code>, <code className="font-mono text-sm">.rounded_lg()</code>.
              hyuskui components are written in it, so changing a style is a one-line edit the compiler checks.
            </p>
            <InlineCommand command="cargo hyuskui add button" />
          </div>
          <CodeBlock code={snippet} title="src/main.rs" />
        </div>
      </section>

      <section className="mx-auto max-w-6xl px-4 py-16 md:px-8">
        <div className="grid gap-px overflow-hidden rounded-xl border bg-border sm:grid-cols-2 lg:grid-cols-4">
          {features.map(({ icon: Icon, title, body }) => (
            <div key={title} className="flex flex-col gap-3 bg-background p-6">
              <Icon className="size-5 text-ember" />
              <h3 className="font-semibold">{title}</h3>
              <p className="text-sm text-muted-foreground">{body}</p>
            </div>
          ))}
        </div>
      </section>
    </main>
  );
}
