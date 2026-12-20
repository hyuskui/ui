import type { Metadata } from "next";
import Link from "next/link";

import { pageMetadata } from "@/lib/metadata";

import { CodeBlock } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";

export const metadata: Metadata = pageMetadata({
  title: "Theming",
  description: "One global struct controls every color and radius.",
  path: "/docs/theming",
});

const tokens: [string, string][] = [
  ["background / foreground", "The window surface and default text."],
  ["card / card_foreground", "Raised surfaces such as Card and Alert."],
  ["primary / primary_foreground", "The main action color, used by the default Button."],
  ["secondary / secondary_foreground", "Lower-emphasis actions."],
  ["muted / muted_foreground", "Subtle fills and secondary text."],
  ["accent / accent_foreground", "Hover fills for ghost and outline controls."],
  ["destructive / destructive_foreground", "Dangerous actions and errors."],
  ["border / input / ring", "Outlines, form borders and the focus ring."],
  ["radius", "The base corner radius. Cards use radius × 1.5."],
];

const provider = `use crate::ui::theme_provider::{follow_system_appearance, ThemeProvider, ThemeMode};

// At startup, after theme::init(cx):
ThemeProvider::new(ThemeMode::System).install(cx);

// In every window you open:
cx.open_window(options, |window, cx| {
    follow_system_appearance(window, cx);
    cx.new(|cx| Root::new(cx))
})
.detach_and_log_err(cx);`;

const switchMode = `use crate::ui::theme_provider::{set_theme_mode, ModeToggle, ThemeMode};

// A menu of Light, Dark and System, as in shadcn's mode toggle:
ModeToggle::new("mode-toggle")

// Or from any control:
set_theme_mode(ThemeMode::Dark, cx);`;

const ownThemes = `ThemeProvider::new(ThemeMode::System)
    .light(Theme::ember)
    .dark(Theme::dark)
    .install(cx);`;

const customTheme = `impl Theme {
    pub fn ember() -> Self {
        Self {
            primary: c(18.0, 88.0, 54.0),
            primary_foreground: c(0.0, 0.0, 100.0),
            radius: px(12.0),
            ..Self::light()
        }
    }
}`;

export default function ThemingPage() {
  return (
    <DocsPage href="/docs/theming" title="Theming" description="One global struct controls every color and radius.">
      <P>
        Components never hardcode colors. They read them from the <Code>Theme</Code> global through{" "}
        <Code>cx.theme()</Code>. Change a token and every component follows.
      </P>

      <H2>Tokens</H2>
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <tbody>
            {tokens.map(([name, use]) => (
              <tr key={name} className="border-b last:border-0">
                <td className="w-2/5 px-4 py-2.5 font-mono text-xs">{name}</td>
                <td className="px-4 py-2.5 text-muted-foreground">{use}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <H2>Light, dark and system</H2>
      <P>
        <Code>Theme::light()</Code> and <Code>Theme::dark()</Code> ship by default. Add the{" "}
        <Link href="/docs/components/theme-provider" className="font-medium underline underline-offset-4">
          Theme Provider
        </Link>{" "}
        with <Code>cargo hyuskui add theme_provider</Code> to pick between them, or to follow the OS and switch when it
        does:
      </P>
      <CodeBlock code={provider} />
      <P>Then switch modes at runtime. Every window redraws in the new theme:</P>
      <CodeBlock code={switchMode} />

      <H2>Your own theme</H2>
      <P>Start from a built-in theme and override only what you need:</P>
      <CodeBlock code={customTheme} />
      <P>Give the provider your themes for light and dark mode:</P>
      <CodeBlock code={ownThemes} />
    </DocsPage>
  );
}
