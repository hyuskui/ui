import type { Metadata } from "next";

import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P, Step, Steps } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";

const description = "Save a file and see the change in the running window, with its state kept.";

export const metadata: Metadata = pageMetadata({ title: "Hot Reload", description, path: "/docs/hot-reload" });

const feature = `[features]
hot-reload = ["gpui/hot-reload"]`;

export default function HotReloadPage() {
  return (
    <DocsPage href="/docs/hot-reload" title="Hot Reload" description={description}>
      <P>
        GPUI 0.3 can replace code in a running app. Only what you changed is compiled, then the window redraws with it.
        The app doesn&apos;t restart, so open dialogs, typed text and scroll positions stay. hyuskui components are files
        in your own crate, so editing <Code>src/ui/button.rs</Code> or <Code>src/theme.rs</Code> reloads like the rest of
        your code.
      </P>

      <Steps>
        <Step title="Install the Dioxus CLI">
          <InlineCommand command="cargo install dioxus-cli --version 0.7.10 --locked" />
          <P>
            GPUI uses Dioxus&apos;s patching library, and the CLI has to be the same version. Your app doesn&apos;t
            depend on Dioxus otherwise.
          </P>
        </Step>
        <Step title="Add the feature">
          <CodeBlock code={feature} lang="toml" title="Cargo.toml" />
        </Step>
        <Step title="Run your app with it">
          <InlineCommand command="~/.cargo/bin/dx serve --hot-patch --platform macos --features hot-reload" />
          <P>
            On Linux or Windows, change <Code>macos</Code> to <Code>linux</Code> or <Code>windows</Code>. The full path
            matters: Deno installs a different program that is also named{" "}
            <Code>dx</Code>. The terminal prints <Code>Hot-patching</Code> each time you save.
          </P>
        </Step>
      </Steps>

      <H2>What needs a restart</H2>
      <P>
        Anything <Code>render</Code> runs is patched: layout, colors, text and the components it builds. These are not, so
        press <Code>r</Code> in the terminal to rebuild:
      </P>
      <ul className="ml-6 flex list-disc flex-col gap-2 leading-7 text-foreground/90">
        <li>Adding, removing or retyping a struct&apos;s fields. Values already in memory have the old shape.</li>
        <li>
          Code that has already run, such as <Code>main</Code> or the <Code>cx.new</Code> that created an input.
        </li>
        <li>
          <Code>Cargo.toml</Code>, and crates outside your project.
        </li>
      </ul>
      <P>
        It works in debug builds on macOS, Linux, Windows and iOS, not in the browser. macOS doesn&apos;t redraw a window
        that others cover completely, so keep the app visible while you edit.
      </P>

      <H2>Working on hyuskui itself</H2>
      <P>
        In the repository, <Code>apps/previews/dev.sh</Code> opens any demo this way and reloads it as you edit{" "}
        <Code>registry/</Code>:
      </P>
      <InlineCommand command="apps/previews/dev.sh input/sizes" />
      <P>
        <Code>apps/ios/dev.sh</Code> does the same for the iOS gallery on the Simulator. Keep one simulator booted. The
        bundle identifier in <Code>apps/ios/Dioxus.toml</Code> must match a provisioning profile, or <Code>dx</Code> fails
        at code signing.
      </P>
      <InlineCommand command="apps/ios/dev.sh ios/paywall" />
    </DocsPage>
  );
}
