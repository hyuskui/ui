import type { Metadata } from "next";

import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
import { registry } from "@/__registry__";

export const metadata: Metadata = { title: "Installation" };

const cargoToml = `[dependencies]
gpui = "0.2.2"`;

const modRs = `// src/ui/mod.rs
pub mod button;
pub mod card;`;

const mainRs = `mod theme;
mod ui;

use gpui::{div, prelude::*, px, size, App, Application, Bounds, Context, Window, WindowBounds, WindowOptions};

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
    Application::new().run(|cx: &mut App| {
        theme::init(cx);
        let bounds = Bounds::centered(None, size(px(480.0), px(320.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| HelloWorld),
        )
        .unwrap();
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
            GPUI also builds from the Zed repository if you need unreleased fixes:{" "}
            <Code>gpui = {"{ git = \"https://github.com/zed-industries/zed\" }"}</Code>.
          </P>
        </Step>
        <Step title="Add the theme">
          <InlineCommand command="hyuskui init" />
          <P>
            Or create <Code>src/theme.rs</Code> by hand with this file. It holds every color and radius the
            components use.
          </P>
          <CodeBlock code={theme.files[0].content} title="src/theme.rs" />
        </Step>
        <Step title="Add components">
          <InlineCommand command="hyuskui add button card" />
          <P>
            Each component is copied to <Code>src/ui/</Code>. When copying by hand, register it in the module file:
          </P>
          <CodeBlock code={modRs} />
        </Step>
        <Step title="Use it">
          <CodeBlock code={mainRs} title="src/main.rs" />
          <InlineCommand command="cargo run" />
        </Step>
      </Steps>

      <H2>Platform requirements</H2>
      <P>
        GPUI runs on macOS (Metal), Linux (Vulkan with X11 or Wayland) and Windows. On macOS you need Xcode
        and its command line tools. See the GPUI README for the latest system packages on Linux.
      </P>
    </DocsPage>
  );
}
