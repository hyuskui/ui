import type { Metadata } from "next";
import Link from "next/link";

import { pageMetadata } from "@/lib/metadata";

import { CodeBlock, InlineCommand } from "@/components/code-block";
import { StarNote } from "@/components/star-note";
import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
import { registry } from "@/__registry__";

export const metadata: Metadata = pageMetadata({
  title: "Installation",
  description: "Set up a GPUI app and add your first component.",
  path: "/docs/installation",
});

const cargoToml = `[dependencies]
gpui = "0.3"
gpui_platform = { version = "0.3", features = ["font-kit", "wayland", "x11"] }`;

const modRs = `// src/ui/mod.rs
pub mod button;
pub mod card;`;

const mainRs = `mod theme;
mod ui;

use gpui::{div, prelude::*, px, size, App, Bounds, Context, Window, WindowBounds, WindowOptions};

use theme::ActiveTheme;
use ui::button::Button;

struct HelloWorld;

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.background)
            .child(Button::new("hello", "Hello, hyuskui").on_click(|_, _, _| println!("clicked")))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        theme::init(cx);
        let bounds = Bounds::centered(None, size(px(480.0), px(320.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| HelloWorld),
        )
        .detach_and_log_err(cx);
    });
}`;

export default function InstallationPage() {
  const theme = registry.find((item) => item.name === "theme")!;
  return (
    <DocsPage href="/docs/installation" title="Installation" description="Set up a GPUI app and add your first component.">
      <Steps>
        <Step title="Create a project">
          <InlineCommand command="cargo new my-app && cd my-app" />
        </Step>
        <Step title="Add GPUI">
          <CodeBlock code={cargoToml} lang="toml" title="Cargo.toml" />
          <P>
            <Code>font-kit</Code> draws text on macOS, and <Code>wayland</Code> and <Code>x11</Code> open windows on
            Linux. GPUI 0.3 needs a recent Rust. hyuskui is tested with 1.100, so if{" "}
            <Code>rustc --version</Code> shows an older one, run <Code>rustup update stable</Code> first.
          </P>
        </Step>
        <Step title="Install the CLI">
          <InlineCommand command="cargo install hyuskui" />
          <StarNote />
        </Step>
        <Step title="Add the theme">
          <InlineCommand command="cargo hyuskui init" />
          <P>
            Or create <Code>src/theme.rs</Code> by hand with this file. It holds every color and radius the
            components use.
          </P>
          <CodeBlock code={theme.files[0].content} title="src/theme.rs" />
        </Step>
        <Step title="Add components">
          <InlineCommand command="cargo hyuskui add button card" />
          <P>
            Each component is copied to <Code>src/ui/</Code> and registered in <Code>src/ui/mod.rs</Code>. When
            copying by hand, register it yourself:
          </P>
          <CodeBlock code={modRs} />
        </Step>
        <Step title="Use it">
          <CodeBlock code={mainRs} title="src/main.rs" />
          <InlineCommand command="cargo run" />
          <P>
            To see edits in the running window without restarting it, set up{" "}
            <Link href="/docs/hot-reload" className="font-medium underline underline-offset-4">hot reload</Link>.
          </P>
        </Step>
      </Steps>

      <H2>Platform requirements</H2>
      <P>
        GPUI runs on macOS (Metal), Linux (Vulkan with X11 or Wayland) and Windows. On macOS you need Xcode
        and its command line tools. See the GPUI README for the latest system packages on Linux.
      </P>
      <P>
        If a macOS build fails with <Code>metal shader compilation failed</Code>, Xcode is missing its Metal
        toolchain. Install it from Xcode&apos;s Components settings, or skip build-time shaders by enabling the{" "}
        <Code>runtime_shaders</Code> feature on <Code>gpui_platform</Code>.
      </P>
    </DocsPage>
  );
}
