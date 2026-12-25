import type { Metadata } from "next";
import Link from "next/link";

import { registry } from "@/__registry__";
import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";
import { pageMetadata } from "@/lib/metadata";
import { androidHref, androidSlug, isAndroidPage } from "@/lib/registry-types";

const description =
  "Components built for Android phones: Material 3 Expressive lists, app bars, sheets, dialogs, pickers and menus, in GPUI through gpui-mobile.";

export const metadata: Metadata = pageMetadata({ title: "Android", description, path: "/docs/android" });

const all = registry.filter(isAndroidPage);
// Store integrations have no screen of their own, so they get a link instead of a screenshot.
const components = all.filter((item) => item.example);
const integrations = all.filter((item) => !item.example);

function A({ href, children }: { href: string; children: React.ReactNode }) {
  return (
    <a href={href} className="font-medium underline underline-offset-4">
      {children}
    </a>
  );
}

export default function AndroidPage() {
  return (
    <DocsPage href="/docs/android" title="Android" description={description}>
      <P>
        The components under{" "}
        <Link href="/docs/components" className="font-medium underline underline-offset-4">
          Components
        </Link>{" "}
        are made for a mouse and keyboard. Like the{" "}
        <Link href="/docs/ios" className="font-medium underline underline-offset-4">
          iOS set
        </Link>
        , the Android set is its own: Material 3 Expressive shapes and color roles, Roboto, 48dp touch targets, and
        what Android users expect, such as Back closing a sheet and swiping a row away. It is still GPUI and Rust, and
        it reads the same <Code>crate::theme</Code> as everything else. On the web and desktop the components answer to
        the mouse, which is how the previews on these pages work.
      </P>

      <div className="grid grid-cols-2 gap-4 sm:grid-cols-3">
        {components.map((item) => {
          const slug = androidSlug(item.name);
          return (
            <Link
              key={item.name}
              href={androidHref(item.name)}
              className="group flex flex-col gap-2 rounded-xl border p-3 transition-colors hover:bg-muted/50"
            >
              <div className="overflow-hidden rounded-[18px] border bg-muted">
                {/* eslint-disable-next-line @next/next/no-img-element -- static screenshots, already sized */}
                <img src={`/android/${slug}.png`} alt="" className="aspect-[412/915] w-full dark:hidden" />
                {/* eslint-disable-next-line @next/next/no-img-element */}
                <img src={`/android/${slug}-dark.png`} alt="" className="hidden aspect-[412/915] w-full dark:block" />
              </div>
              <span className="text-sm font-medium">{item.title}</span>
            </Link>
          );
        })}
      </div>

      {integrations.length > 0 && (
        <P>
          {integrations.map((item, i) => (
            <span key={item.name}>
              {i > 0 && ", "}
              <Link href={androidHref(item.name)} className="font-medium underline underline-offset-4">
                {item.title}
              </Link>
            </span>
          ))}{" "}
          connects the Paywall to Google Play, and has no screen of its own.
        </P>
      )}

      <H2>GPUI on Android</H2>
      <P>
        GPUI does not support Android yet. Zed ships backends for macOS, Windows, Linux, the web and iOS, but none for
        Android. So hyuskui runs its Android set on <A href="https://github.com/itsbalamurali/gpui-mobile">gpui-mobile</A>,
        a community platform layer that implements GPUI&apos;s <Code>Platform</Code> trait for Android. It builds on
        the same <Code>gpui</Code> 0.3 from crates.io, draws with wgpu on Vulkan (or GL ES 3.0), and lays out text with
        cosmic-text. It needs Android 8.0 (API 26) or later, the Android NDK and{" "}
        <A href="https://github.com/bbqsrc/cargo-ndk">cargo-ndk</A>.
      </P>
      <P>
        gpui-mobile is maintained outside Zed and hyuskui, and it is offered under Apache-2.0, GPL-3.0 or AGPL-3.0. When
        GPUI gains its own Android backend, the Android set will move to it, as the iOS set uses GPUI&apos;s{" "}
        <Code>gpui_platform_ios</Code>.
      </P>

      <H2>Installation</H2>
      <P>
        For a new app, start with <Code>cargo hyuskui new my-app</Code>: it creates a crate that runs on Android and
        iPhone, with gpui-mobile, the entry point and the Gradle project below already set up.{" "}
        <Link href="/docs/installation#iphone-and-android" className="font-medium underline underline-offset-4">
          Start a phone app
        </Link>
        . Then add components with the CLI. Every Android component also brings the shared kit it builds on.
      </P>
      <InlineCommand command="cargo hyuskui add android/top-app-bar android/list android/navigation-bar" />
      <P>
        In an existing project, build your app as a <Code>cdylib</Code> with these dependencies. Pin gpui-mobile to a commit: it has no
        releases yet, and this is the one hyuskui is tested against.
      </P>
      <CodeBlock
        title="Cargo.toml"
        code={`[lib]
crate-type = ["cdylib", "lib"]

[dependencies]
gpui = { version = "=0.3.0", default-features = false }

[target.'cfg(target_os = "android")'.dependencies]
gpui-mobile = { git = "https://github.com/itsbalamurali/gpui-mobile", rev = "a6d4262a4d2b5cb75faf609b9e325e4df08f78c4", default-features = false }
android-activity = { version = "0.6.1", features = ["native-activity"] }`}
      />
      <P>
        The entry point is <Code>android_main</Code>. gpui-mobile creates the platform from the activity, and GPUI runs
        on it:
      </P>
      <CodeBlock
        title="src/lib.rs"
        code={`#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use gpui_mobile::android::jni;

    jni::install_panic_hook();
    jni::init_platform(&app);
    let platform = jni::shared_platform().expect("gpui-mobile platform");
    gpui::Application::with_platform(platform.into_rc()).run(|cx| {
        // Load Roboto, set the theme and open a window, as on desktop.
    });
}`}
      />
      <P>
        Build it with <Code>cargo ndk -t arm64-v8a --platform 26 -o app/src/main/jniLibs build --release</Code> and
        package it with Gradle. The app&apos;s Gradle project compiles gpui-mobile&apos;s Java sources (its{" "}
        <Code>src/android/java</Code>) and launches <Code>GalleryActivity</Code>, a small subclass of{" "}
        <Code>dev.gpui.mobile.GpuiInputActivity</Code> that keeps the splash screen up until GPUI&apos;s first frame is
        on screen, so the app never opens on a black window. To let a sheet or
        dialog close on Back, set <Code>android:enableOnBackInvokedCallback=&quot;false&quot;</Code> on the
        application: from API 36, predictive back otherwise keeps the Back key from reaching the app.{" "}
        <Code>apps/android/gradle</Code> in the repository is a complete project to copy.
      </P>
      <P>
        The components set their type in Roboto. Android ships it, but GPUI loads fonts itself, so bundle Roboto Regular
        and Medium and add them with <Code>cx.text_system().add_fonts</Code>.
      </P>

      <H2>Try the gallery</H2>
      <P>
        <Code>apps/android</Code> runs every demo on a phone or the Android Emulator, the Android set first. Start an
        emulator, then:
      </P>
      <InlineCommand command="apps/android/run-emulator.sh android/list" />
      <P>
        That&apos;s a debug build. With debug assertions, wgpu names every Vulkan object and the emulator&apos;s Vulkan
        driver crashes doing it, so <Code>apps/android/Cargo.toml</Code> builds <Code>wgpu-types</Code> without them.
        Add the same <Code>[profile.dev.package.wgpu-types]</Code> override to your own app. <Code>RELEASE=1</Code>{" "}
        builds in release and <Code>DARK=1</Code> opens the dark theme.
      </P>

      <H2>Status</H2>
      <P>
        Experimental. gpui-mobile is young and GPUI has no Android backend of its own, and CI checks that every Android
        component compiles for <Code>aarch64-linux-android</Code>.
      </P>
    </DocsPage>
  );
}
