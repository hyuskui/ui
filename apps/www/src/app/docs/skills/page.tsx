import type { Metadata } from "next";
import Link from "next/link";

import { skill } from "@/__registry__/skill";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { type AgentPrompt, CopyPrompt } from "@/components/copy-prompt";
import { Code, DocsPage, H2, H3, P } from "@/components/docs-page";
import { InstallTabs } from "@/components/install-tabs";
import { pageMetadata } from "@/lib/metadata";

const description = "Give your AI assistant deep knowledge of hyuskui components, the CLI and GPUI patterns.";

export const metadata: Metadata = pageMetadata({ title: "Skills", description, path: "/docs/skills" });

const SKILL_URL = "https://ui.hyuskui.com/skills/hyuskui/SKILL.md";

const installPrompt = (agent: string, logo: AgentPrompt["logo"], flag: string): AgentPrompt => ({
  agent,
  logo,
  prompt: `Install the hyuskui skill for this project by running \`npx skills add ${SKILL_URL} -a ${flag} -y\`. Then read the installed SKILL.md and use it whenever you work on GPUI UI here: check Cargo.toml and src/ui/mod.rs first, add missing components with \`cargo hyuskui add <name>\` instead of writing them by hand, and style with cx.theme() tokens. Tell me when it's installed.`,
});

const agentPrompts = [
  installPrompt("Claude Code", "claude", "claude-code"),
  installPrompt("Codex", "codex", "codex"),
  installPrompt("Cursor", "cursor", "cursor"),
];

const prompts = [
  "Add a settings dialog with a name input and a save button.",
  "Show a sheet with filters when I click the toolbar button.",
  "Make an area chart of daily visitors with a gradient.",
  "Switch the app to the dark theme.",
];

const included: [string, React.ReactNode][] = [
  [
    "Project Context",
    <>
      Checks that <Code>gpui</Code> is pinned to the tested Zed commit, which components are listed in{" "}
      <Code>src/ui/mod.rs</Code>, and that <Code>theme::init</Code> runs at startup, before it writes any UI code.
    </>,
  ],
  [
    "CLI Commands",
    <>
      When to run <Code>cargo hyuskui init</Code>, <Code>add</Code>, <Code>list</Code> and <Code>diff</Code>, and to
      run <Code>diff</Code> before <Code>--overwrite</Code> so your edits aren&apos;t lost.
    </>,
  ],
  [
    "Component Patterns",
    <>
      Builders with unique ids. Controlled state, where your view owns <Code>open</Code> and{" "}
      <Code>selected</Code> and handles <Code>on_open_change</Code>. Text inputs as entities. A single{" "}
      <Code>Toaster</Code>. Overlays that need no portal.
    </>,
  ],
  [
    "Theming",
    <>
      The theme tokens, styling with <Code>cx.theme()</Code> instead of hard-coded colors, switching between light
      and dark, and where to make changes.
    </>,
  ],
  [
    "Charts",
    <>
      <Code>Chart</Code>, <Code>PieChart</Code>, <Code>RadarChart</Code> and <Code>RadialChart</Code>, and
      where to find the 65 examples in the <Link href="/charts/area" className="font-medium underline underline-offset-4">charts gallery</Link>.
    </>,
  ],
  [
    "Component Index",
    <>
      Every component in the registry, with a description. This list is regenerated on every release of
      this site, so it&apos;s never out of date.
    </>,
  ],
];

export default function SkillsPage() {
  return (
    <DocsPage href="/docs/skills" title="Skills" description={description}>
      <P>
        Skills give AI assistants such as Claude Code, Cursor and Codex project-aware context about hyuskui. Once
        installed, your assistant knows how to find, install, compose and theme components in a GPUI app. For
        example, you can ask it to:
      </P>
      <ul className="ml-6 list-disc space-y-1 text-[15px] leading-7 italic">
        {prompts.map((prompt) => (
          <li key={prompt}>{prompt}</li>
        ))}
      </ul>
      <P>
        The assistant uses the hyuskui CLI and the patterns below instead of guessing at GPUI APIs or writing
        components from scratch.
      </P>

      <H2>Install</H2>
      <P>Paste a prompt into your assistant and it installs the skill for you:</P>
      <CopyPrompt prompts={agentPrompts} />
      <P>Or install it yourself:</P>
      <InstallTabs
        command={
          <>
            <InlineCommand command={`npx skills add ${SKILL_URL}`} />
            <P>
              This installs the skill for the assistants you choose. They load it automatically when you work
              with hyuskui. See <a href="https://skills.sh" className="font-medium underline underline-offset-4">skills.sh</a>{" "}
              for more about skills.
            </P>
          </>
        }
        manual={
          <>
            <P>
              For Claude Code, save the file as <Code>~/.claude/skills/hyuskui/SKILL.md</Code>, or as{" "}
              <Code>.claude/skills/hyuskui/SKILL.md</Code> in a single project:
            </P>
            <InlineCommand command={`mkdir -p ~/.claude/skills/hyuskui && curl -fsSL ${SKILL_URL} -o ~/.claude/skills/hyuskui/SKILL.md`} />
            <CodeBlock code={skill} lang="markdown" title="SKILL.md" />
          </>
        }
      />

      <H2>What&apos;s Included</H2>
      <P>The skill gives your assistant knowledge of:</P>
      {included.map(([title, body]) => (
        <div key={title} className="flex flex-col gap-2">
          <H3>{title}</H3>
          <P>{body}</P>
        </div>
      ))}

      <H2>How It Works</H2>
      <ol className="ml-6 list-decimal space-y-2 text-[15px] leading-7">
        <li>
          <strong>Project detection.</strong> The skill activates in a Rust project that uses GPUI, or that has{" "}
          <Code>src/theme.rs</Code> and <Code>src/ui/mod.rs</Code> from hyuskui.
        </li>
        <li>
          <strong>Context check.</strong> Before writing code, the assistant reads <Code>Cargo.toml</Code> and{" "}
          <Code>src/ui/mod.rs</Code> to see the GPUI version and which components are installed.
        </li>
        <li>
          <strong>Install, don&apos;t invent.</strong> If a component is missing, the assistant runs{" "}
          <Code>cargo hyuskui add</Code> rather than writing a substitute.
        </li>
        <li>
          <strong>Full API on demand.</strong> For a component&apos;s builder methods and working examples, it
          fetches <Code>/r/&lt;name&gt;.json</Code> from this site.
        </li>
      </ol>

      <H2>Learn More</H2>
      <ul className="ml-6 list-disc space-y-1 text-[15px] leading-7">
        <li>
          <Link href="/docs/cli" className="font-medium underline underline-offset-4">CLI</Link>: every command and flag
        </li>
        <li>
          <Link href="/docs/theming" className="font-medium underline underline-offset-4">Theming</Link>: tokens, and light and dark themes
        </li>
        <li>
          <Link href="/docs/components" className="font-medium underline underline-offset-4">Components</Link>: every component with
          previews and code
        </li>
        <li>
          <a href="https://skills.sh" className="font-medium underline underline-offset-4">skills.sh</a>: the open skills
          directory and CLI
        </li>
      </ul>
    </DocsPage>
  );
}
