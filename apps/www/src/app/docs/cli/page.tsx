import type { Metadata } from "next";

import { pageMetadata } from "@/lib/metadata";

import { CodeBlock, InlineCommand } from "@/components/code-block";
import { Code, DocsPage, H2, P } from "@/components/docs-page";

export const metadata: Metadata = pageMetadata({
  title: "CLI",
  description: "Add components to your project from the command line.",
  path: "/docs/cli",
});

const commands: [string, string][] = [
  ["cargo hyuskui new <name>", "Creates an app for iPhone and Android: one Rust crate with the iOS Info.plist, icon and privacy manifest, the Android gradle project, and the deploy settings. --id sets the bundle and application ID (default com.example.<name>); --display-name the name under the icon. Then cargo hyuskui dev runs it."],
  ["cargo hyuskui init", "Writes src/theme.rs, creates src/ui/mod.rs, and declares both modules in main.rs or lib.rs."],
  ["cargo hyuskui add <component...>", "Copies components into src/ui/ and registers them in mod.rs. Runs init first if needed. --all adds everything; --overwrite replaces existing files."],
  ["cargo hyuskui diff <component>", "Shows how your copy differs from the latest registry version."],
  ["cargo hyuskui list", "Lists every component in the registry."],
  ["cargo hyuskui dev", "Runs your app on the iOS Simulator, an iPhone, an Android emulator or an Android phone: i, p and a build and open it, r rebuilds, and saving a source file rebuilds what is open. Needs the hyuskui-deploy crate."],
  ["cargo hyuskui clean", "Frees disk space: removes the builds in target/ you haven't built for 7 days (--days), deploy's dry runs, and, inside the builds it keeps, crates compiled from versions or Rust toolchains you've moved past. --outdated removes only those and keeps every build; --all removes every build but keeps deploy's .ipa and .aab files; --dry-run only shows."],
];

const deployCommands: [string, string][] = [
  ["cargo hyuskui deploy doctor", "Checks that this computer and project can ship: toolchains, signing, icon, privacy manifest and keys, each with a one-line fix. --online also proves the keys with read-only store calls; --json for scripts."],
  ["cargo hyuskui deploy ios submit", "cargo build --release for the device, then the .app, icon, signing and .ipa, then Apple's validation and upload. The build lands in TestFlight, not App Review."],
  ["cargo hyuskui deploy android submit", "cargo ndk and gradle build a signed .aab, then the Play Developer API puts it on a track: internal by default, or --track, --release-status and --rollout."],
];

export default function CliPage() {
  return (
    <DocsPage
      href="/docs/cli"
      title="CLI"
      description="Add components to your project from the command line."
    >
      <P>
        Install the <Code>hyuskui</Code> crate with cargo, then run <Code>cargo hyuskui</Code> from
        anywhere inside your project. The components are bundled into the binary, so it works offline.
      </P>
      <InlineCommand command="cargo install hyuskui" />

      <H2>Commands</H2>
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <tbody>
            {commands.map(([cmd, what]) => (
              <tr key={cmd} className="border-b last:border-0">
                <td className="w-2/5 px-4 py-2.5 font-mono text-xs">{cmd}</td>
                <td className="px-4 py-2.5 text-muted-foreground">{what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <H2>Dev</H2>
      <P>
        <Code>cargo hyuskui dev</Code> works like <Code>npx expo start</Code>. Run it in the app&apos;s crate and press{" "}
        <Code>i</Code> for the iOS Simulator or <Code>a</Code> for Android. It builds with cargo, installs the app and
        opens it, and the app&apos;s logs scroll above a menu at the bottom of the terminal. After that, saving any
        source file the app is built from, including path dependencies outside the crate, rebuilds and reopens
        everything that is open. <Code>r</Code> rebuilds by hand, <Code>w</Code> turns rebuild on save off and on, and{" "}
        <Code>q</Code> or Ctrl-C quits and stops any running build. The simulator and emulator keep running.
      </P>
      <P>
        Each change is a real incremental build plus an install, not hot reload. On the gallery, a save is open again
        on the iOS Simulator in about 10 seconds; Android builds Rust in release (a debug wgpu build crashes on the
        emulator), so it takes longer. With no simulator running, dev boots the newest iPhone simulator; with no Android
        device attached, it starts your first emulator. <Code>--device</Code> picks a simulator by name or UDID, or an
        Android serial.
      </P>
      <P>
        Android dev builds get <Code>.preview</Code> added to the application ID, so they install next to the store
        build, whose signature a debug build can&apos;t replace. dev never uninstalls anything. When iOS and Android
        are separate crates, point each at the other so one terminal opens both:
      </P>
      <CodeBlock
        lang="toml"
        code={`[package.metadata.hyuskui.dev]
android = "../android"        # in the iOS crate; ios = "../ios" in the Android one
# android-id-suffix = ""      # install over the store build instead`}
      />
      <P>
        <Code>p</Code> runs the app on an iPhone, over the cable or Wi-Fi once the phone has been paired. Pair it once:
        connect it with a cable, unlock it, tap Trust, and turn on Developer Mode in Settings → Privacy &amp; Security.
        The phone has to be unlocked when the app opens. Signing needs an Apple Development certificate in your
        keychain and a development profile that lists the phone. dev uses one already on your computer, such as the
        one Xcode makes. Without one, it makes one with the same App Store Connect API key <Code>deploy</Code> uses.
        Before it adds anything to your Apple account, it lists what it will add and waits for <Code>y</Code>: the
        profile, and registering the phone if it isn&apos;t registered yet. A registered iPhone takes one of the
        year&apos;s 100 device slots, and can be disabled but not removed until the membership renews.
        <Code>--new-profile</Code> makes a fresh profile, for example after you register another phone.
      </P>
      <P>
        Unlike Android, the iPhone build keeps the real bundle ID, so it replaces a TestFlight or App Store copy of the
        app on that phone. <Code>--phone</Code> picks an iPhone by name or UDID when more than one is paired.
      </P>

      <H2>Deploy</H2>
      <P>
        <Code>cargo hyuskui deploy</Code> ships your app to the App Store and Google Play from your own computer, with the
        command shape of <Code>eas submit</Code>. There is no build service and no build quota: submit runs a plain{" "}
        <Code>cargo build --release</Code> and packages, signs and uploads the result. It lives in its own crate, so
        people who only copy components don&apos;t install it.
      </P>
      <InlineCommand command="cargo install hyuskui-deploy" />
      <div className="overflow-hidden rounded-lg border">
        <table className="w-full text-sm">
          <tbody>
            {deployCommands.map(([cmd, what]) => (
              <tr key={cmd} className="border-b last:border-0">
                <td className="w-2/5 px-4 py-2.5 font-mono text-xs">{cmd}</td>
                <td className="px-4 py-2.5 text-muted-foreground">{what}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>
        Every command takes <Code>--profile</Code>, <Code>--dry-run</Code> (builds, but sends nothing) and{" "}
        <Code>--non-interactive</Code>. Submit can also upload a file you already have with <Code>--ipa</Code> or{" "}
        <Code>--aab</Code>, or the last one it built with <Code>--latest</Code>. Build numbers and version codes default
        to <Code>auto</Code>: one more than the store already has. iOS needs a Mac with Xcode; Android needs the Android
        SDK, NDK and cargo-ndk. It is tested on macOS; on Windows, doctor says it is unverified and links to the issue
        tracker.
      </P>
      <P>
        In a terminal, submit draws a live view under your prompt: the running step with a spinner, the last lines of
        its build log, and a progress bar while the bundle uploads. Before anything is sent it shows what will go: app,
        file, version and, on Android, the track, release status and rollout, which you can change there with the arrow
        keys or <Code>e</Code>. Enter uploads and <Code>q</Code> cancels. A release that reaches people on Google Play
        needs <Code>y</Code>, not Enter. If a build fails, its real error is printed with the path to the whole log.
        Doctor fills in each check as it finishes. In CI, in a pipe, with <Code>--json</Code> or with{" "}
        <Code>--non-interactive</Code>, output is plain lines instead.
      </P>
      <CodeBlock
        title="Cargo.toml"
        lang="toml"
        code={`[package.metadata.hyuskui.ios]
bundle-id = "com.example.myapp"
info-plist = "ios/Info.plist"
assets = "ios/Assets.xcassets"
privacy-manifest = "ios/PrivacyInfo.xcprivacy"

[package.metadata.hyuskui.android]
application-id = "com.example.myapp"
gradle-dir = "android"

[package.metadata.hyuskui.submit.production.android]
track = "internal"`}
      />
      <P>
        Keys never go in the repo. Deploy reads environment variables, or env files in <Code>~/.config/hyuskui/</Code>:{" "}
        <Code>asc.env</Code> for the App Store Connect API key and your Apple team, and <Code>android.env</Code> for the
        upload keystore, plus a Google Play service account key in <Code>play-service-account.json</Code>. Passwords
        reach jarsigner through its environment or a file, never its command line, and doctor fails a key file other
        users can read. <Code>cargo hyuskui deploy doctor</Code> prints where to create each one.
      </P>

      <H2>Registry</H2>
      <P>
        The CLI ships the same components this site shows. This site also publishes them as JSON at{" "}
        <Code>/r/&lt;name&gt;.json</Code>, with the full list at <Code>/r/index.json</Code>.
      </P>

      <H2>Starring the repo</H2>
      <P>
        After your first <Code>init</Code> or <Code>add</Code>, the CLI prints one line with a link to star hyuskui/ui on
        GitHub. It shows once per machine, never in CI or without a terminal, and not with <Code>HYUSKUI_NO_STAR</Code>{" "}
        set. The CLI never stars anything itself.
      </P>
    </DocsPage>
  );
}
