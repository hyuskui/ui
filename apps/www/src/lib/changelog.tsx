import Link from "next/link";

import { Code, H3, P } from "@/components/docs-page";

/**
 * Entries on /docs/changelog and /rss.xml, newest first. Titles follow ui.shadcn.com:
 * "Month Year - What shipped". Keep every claim true to the git history.
 */
export type ChangelogEntry = {
  /** ISO date the work shipped. */
  date: string;
  title: string;
  /** One or two plain sentences, for the RSS feed. */
  summary: string;
  body: React.ReactNode;
};

function A({ href, children }: { href: string; children: React.ReactNode }) {
  const external = href.startsWith("http");
  return external ? (
    <a href={href} className="font-medium underline underline-offset-4">
      {children}
    </a>
  ) : (
    <Link href={href} className="font-medium underline underline-offset-4">
      {children}
    </Link>
  );
}

function List({ items }: { items: React.ReactNode[] }) {
  return (
    <ul className="ml-6 flex list-disc flex-col gap-2 leading-7 text-foreground/90">
      {items.map((item, ix) => (
        <li key={ix}>{item}</li>
      ))}
    </ul>
  );
}

export const changelog: ChangelogEntry[] = [
  {
    date: "2026-12-27",
    title: "NFC",
    summary:
      "NFC reads and writes tags on iOS and Android through one API: links, text and an app record, so tapping a tag opens your app on a screen.",
    body: (
      <>
        <P>
          <A href="/docs/components/nfc">NFC</A> reads a tag and writes one: a link, some text, or a link that opens
          your app. Core NFC backs it on iOS and <Code>NfcAdapter</Code> in reader mode on Android, and the NDEF
          message itself is encoded and decoded in Rust, so both read and write the same bytes and a message says how
          much of the tag it takes before you write.
        </P>
        <List
          items={[
            <>
              <Code>Message::app_link</Code> writes a Universal Link and App Link with an Android app record. Tapping
              the tag opens the app, and <A href="/docs/components/deep-links">deep links</A> hands it the link.
            </>,
            <>
              <A href="/docs/ios/nfc">iOS</A> uses the system&apos;s scanning sheet.{" "}
              <A href="/docs/android/nfc">Android</A> gets <Code>ScanSheet</Code>, since Android has none, and ignores
              a tag for a moment after a write so it doesn&apos;t open straight away.
            </>,
            <>
              <Code>cargo hyuskui dev</Code> and <Code>deploy</Code> sign iPhone builds with the app&apos;s own
              entitlements file, set as <Code>entitlements</Code> in <Code>[package.metadata.hyuskui.ios]</Code>, where
              the provisioning profile allows them. That is how associated domains and NFC get concrete values.
            </>,
            <>
              <Code>DemoNfc</Code> is a pretend tag for previews and tests, and the docs preview writes and reads one in
              the browser.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-25",
    title: "Hot reload in cargo hyuskui dev",
    summary:
      "cargo hyuskui dev hot reloads apps on the iOS Simulator and Android: a save patches the running app in a second or three and keeps its state.",
    body: (
      <>
        <P>
          <Code>cargo hyuskui dev</Code> now runs apps under GPUI&apos;s hot reload on the iOS Simulator and Android.
          Save <Code>src/app.rs</Code> and the running app changes, with its state kept, in about a second on the
          Simulator and three on an Android emulator: a counter
          stays at 3 while the text around it changes. One save patches every open device. An iPhone still rebuilds
          on save, and <Code>--no-hot</Code> rebuilds everywhere.
        </P>
        <P>
          Apps from <Code>cargo hyuskui new</Code> come set up for it. Android takes GPUI from{" "}
          <Code>hyuskui/gpui</Code>, the 0.3.0 release plus Android hot reload, until GPUI releases the change. dev
          writes the hot build&apos;s configuration from the app&apos;s own Info.plist, manifest and Gradle
          dependencies. On
          Android, dev stops the app if anything but <Code>adb</Code> listens on the patch port.{" "}
          <Code>deploy doctor</Code> checks for the Dioxus CLI it needs. The Hot Reload page is now part of the{" "}
          <A href="/docs/cli#hot-reload">CLI docs</A>.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-25",
    title: "hyuskui-deploy on crates.io",
    summary:
      "cargo hyuskui dev and deploy now install from crates.io with cargo install hyuskui-deploy.",
    body: (
      <>
        <P>
          <Code>hyuskui-deploy</Code> 0.1.0 is on crates.io. <Code>cargo install hyuskui-deploy</Code> replaces the
          install from the git repository, and <Code>cargo hyuskui dev</Code>, <Code>deploy</Code> and{" "}
          <Code>new</Code> print the shorter command when the crate is missing. See the{" "}
          <A href="/docs/cli">CLI docs</A>.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-25",
    title: "cargo hyuskui new",
    summary:
      "cargo hyuskui new <name> creates an app for iPhone and Android in one Rust crate, ready for cargo hyuskui dev and deploy.",
    body: (
      <>
        <P>
          The app is one crate: a shared <Code>src/app.rs</Code>, the iOS <Code>Info.plist</Code>, icon and privacy
          manifest, a small Android gradle project, and the <Code>[package.metadata.hyuskui]</Code> settings deploy
          reads. <Code>--id</Code> sets the bundle and application ID, and <Code>--display-name</Code> the name under
          the icon. The template ships inside the CLI, so it works offline.
        </P>
        <P>
          <Code>cargo hyuskui add ios/list android/list</Code> works inside it: components are declared in the
          app&apos;s library, which both the iPhone and the Android build use. Installation now has an iPhone and
          Android path, and the iOS and Android pages start from <Code>new</Code>. The starter screen shows the app&apos;s name, a counter and the next commands for its platform, set in Geist on both phones.
        </P>
        <P>
          Every change to the template or the CLI now creates an app in CI and builds it for the iOS Simulator, for
          iPhone and as an Android APK. A test also fails if the template pins a different GPUI or gpui-mobile than the
          apps the components are tested in.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-25",
    title: "cargo hyuskui dev runs on your iPhone",
    summary:
      "Press p in cargo hyuskui dev to build, sign, install and open the app on a paired iPhone, with its logs in the terminal and a rebuild on every save.",
    body: (
      <>
        <P>
          dev signs with your Apple Development certificate and a development profile that lists the phone. It uses a
          profile already on your computer. Without one, it makes one through the App Store Connect API key{" "}
          <Code>deploy</Code> uses, after listing what it will add to your Apple account and waiting for{" "}
          <Code>y</Code>.
        </P>
        <List
          items={[
            <>Works over the cable, or over Wi-Fi once the phone is paired.</>,
            <>A locked phone, Developer Mode turned off or an unreachable phone each get a message saying what to do.</>,
            <>
              The iPhone build keeps the real bundle ID, so it replaces a TestFlight copy on that phone;{" "}
              <Code>--phone</Code> picks one of several.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-25",
    title: "cargo hyuskui dev and cargo hyuskui clean",
    summary:
      "dev runs your app on the iOS Simulator or Android from one terminal, like npx expo start, and rebuilds on save. clean frees the disk space old builds hold in target/.",
    body: (
      <>
        <P>
          <Code>cargo hyuskui dev</Code> opens a menu under your prompt. <Code>i</Code> builds the app for the iOS
          Simulator, installs it and opens it; <Code>a</Code> does the same on an Android emulator or a phone plugged
          in over USB. The app&apos;s logs scroll above the menu.
        </P>
        <List
          items={[
            <>
              Saving any source file the app is built from rebuilds and reopens what is open. On the gallery a save is
              back on the iOS Simulator in about 10 seconds.
            </>,
            <>A compile error shows the compiler&apos;s message; fix it and save, and dev builds again.</>,
            <>
              Android dev builds install as <Code>&lt;your id&gt;.preview</Code> next to the store build, and dev never
              uninstalls anything.
            </>,
            <>
              <Code>q</Code> or Ctrl-C stops a running build and quits; the simulator and emulator stay up.
            </>,
          ]}
        />
        <P>
          <Code>cargo hyuskui clean</Code> lists every build in <Code>target/</Code> with its size and when it last ran,
          then removes the ones you haven&apos;t built for 7 days, after asking. <Code>--all</Code> removes them all
          but keeps the <Code>.ipa</Code> and <Code>.aab</Code> files deploy made.
        </P>
        <P>
          A build you still use grows too: each <Code>cargo update</Code>, GPUI bump or Rust upgrade compiles crates again
          beside the old copies. Inside the builds it keeps, clean also removes crates from versions and toolchains you
          moved past once they&apos;re 7 days old, and <Code>--outdated</Code> removes only those, right away, keeping
          every build. <Code>dev</Code> and <Code>deploy</Code> say so when the disk has under 10 GB free.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-25",
    title: "A live view for deploy",
    summary:
      "deploy submit and deploy doctor now draw a live view in the terminal: a spinner and log tail while submit builds, an upload progress bar, a review panel before anything is sent, and doctor's checks filling in as they finish.",
    body: (
      <>
        <P>
          Submit used to print each tool&apos;s output in full and end with a yes or no question. In a terminal it now
          draws an inline view under your prompt, and what is done stays in your scrollback.
        </P>
        <List
          items={[
            <>The running step has a spinner and its time, with the last six lines of the build log under it.</>,
            <>Uploading to Google Play shows a progress bar.</>,
            <>
              Before uploading, a panel shows the app, file and version. On Android you can change the track, release
              status and rollout there, and each change is checked the way the flags are. A release that reaches people
              on Google Play needs <Code>y</Code>, not Enter.
            </>,
            <>A failed build prints its real error and the path to the whole log.</>,
            <>
              <Code>deploy doctor</Code> fills in each check as it finishes, with a spinner on the one still running, so
              the slower <Code>--online</Code> calls to App Store Connect and Google Play no longer look stuck.
            </>,
          ]}
        />
        <P>
          CI, pipes and <Code>--non-interactive</Code> get the plain output they had before.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-25",
    title: "Every haptic, on the page",
    summary:
      "The Haptics page now has a live preview of all thirteen haptics, and the Haptics, iOS and Android pages list each one with what UIKit and Android play for it.",
    body: (
      <>
        <P>
          <A href="/docs/components/haptics">Haptics</A> had no preview and never said which haptics there are. It now
          opens with all thirteen: five impacts, selection, success, warning and error, a switch turning on and off, and
          a drag passing or backing out of its action point. Each draws its taps, the strongest tallest, since the
          preview has no haptics backend; in an app the iOS or Android backend plays them.
        </P>
        <P>
          A table on the Haptics, <A href="/docs/ios/haptics">iOS</A> and <A href="/docs/android/haptics">Android</A>{" "}
          pages names the call for each, when to use it, the UIKit generator it plays and the Android constant, with
          what older Android versions get instead.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-25",
    title: "cargo hyuskui deploy",
    summary:
      "Ship to TestFlight and Google Play from your own computer: deploy doctor checks the setup, and deploy ios submit and deploy android submit build with plain cargo, then sign and upload. No build service, no build quota.",
    body: (
      <>
        <P>
          <A href="/docs/cli">cargo hyuskui deploy</A> follows the shape of <Code>eas submit</Code>, without the build
          service. Submit runs <Code>cargo build --release</Code> on your machine, then packages, signs and uploads the
          result, so you can build as often as you like. It lives in its own crate, <Code>hyuskui-deploy</Code>, which{" "}
          <Code>cargo hyuskui deploy</Code> runs when it is installed.
        </P>
        <List
          items={[
            <>
              <Code>deploy doctor</Code> checks Xcode, the Rust targets, the Android SDK, NDK and cargo-ndk, the icon,
              privacy manifest, signing certificate, provisioning profile, upload keystore and store keys, with a fix for
              each failure. <Code>--online</Code> proves the keys with read-only calls to App Store Connect and Google
              Play.
            </>,
            <>
              <Code>deploy ios submit</Code> assembles the .app without an Xcode project: actool compiles the icon,
              codesign signs with your Apple Distribution certificate and App Store profile, and altool validates and
              uploads. The build lands in TestFlight. The build number defaults to one more than App Store Connect has.
            </>,
            <>
              <Code>deploy android submit</Code> builds with cargo-ndk and gradle, signs the .aab with your upload key,
              and puts it on a Play track through the Play Developer API: internal by default, with{" "}
              <Code>--track</Code>, <Code>--release-status</Code> and <Code>--rollout</Code>.
            </>,
            <>
              Keys stay out of the repo, in environment variables or <Code>~/.config/hyuskui/</Code>. Every command has{" "}
              <Code>--dry-run</Code>, and asks before it uploads unless you pass <Code>--non-interactive</Code>.
            </>,
          ]}
        />
        <P>
          The hyuskui gallery went to TestFlight and to Google Play&apos;s internal track this way. Install it with{" "}
          <Code>cargo install --git https://github.com/hyuskui/ui hyuskui-deploy</Code>.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-24",
    title: "Push Notifications for iOS and Android",
    summary:
      "One Rust API for notifications, straight to Apple APNs and Firebase Cloud Messaging with no push service in between: permission, device tokens, foreground delivery, taps, local notifications, and tapped links opened through deep links.",
    body: (
      <>
        <P>
          <A href="/docs/components/push">Push Notifications</A> asks permission, gets the device token for your server,
          hears notifications that arrive while the app is open and the ones people tap, the tap that launched the app
          included, and schedules local notifications. A tapped notification with a <Code>url</Code> goes through your
          deep link router, so it can only open screens you allow. Your server talks to APNs and FCM directly; the page
          has curl and openssl scripts for both that read their keys from the environment.
        </P>
        <List
          items={[
            <>
              <A href="/docs/ios/push">iOS</A> uses UNUserNotificationCenter through a small Swift file, which also adds
              the token callbacks to GPUI&apos;s app delegate. The page covers the <Code>aps-environment</Code>{" "}
              entitlement, the provisioning profile it needs and testing with <Code>simctl push</Code>.
            </>,
            <>
              <A href="/docs/android/push">Android</A> asks for the Android 13 permission, shows notifications on its own
              channel and gets an FCM token. It reads your google-services.json without the Google Services plugin, and
              builds without one, with FCM off. Its tap activity isn&apos;t exported, so no other app can fake a tap,
              and a tap that comes in through the launcher activity is marked <Code>unverified</Code>.
            </>,
            <>
              Both galleries have a demo: a page that says why before the system prompt, a test notification, one that
              opens the Deep Links demo, the token with Copy, and what arrived.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-24",
    title: "Haptics, Share Sheet and Review Prompt for iOS and Android",
    summary:
      "Three native APIs with one Rust call each on iOS and Android: haptics, the system share sheet and the store's review prompt. The iOS and Android sets now play the haptics their platform plays.",
    body: (
      <>
        <P>
          Like payments, each is a small cross-platform module you install a backend for at startup, so the same code runs
          on both phones and does nothing (or says it isn&apos;t set up) on desktop and the web.
        </P>
        <List
          items={[
            <>
              <A href="/docs/components/haptics">Haptics</A>: <Code>impact</Code> in five styles,{" "}
              <Code>selection</Code>, and <Code>notification</Code> for success, warning and error. On{" "}
              <A href="/docs/ios/haptics">iOS</A> they play UIKit&apos;s feedback generators; on{" "}
              <A href="/docs/android/haptics">Android</A>, the haptic feedback constants such as <Code>CONFIRM</Code>,{" "}
              <Code>REJECT</Code> and <Code>TOGGLE_ON</Code>, with predefined vibrations where none fits.
            </>,
            <>
              <A href="/docs/components/share">Share</A> opens UIActivityViewController or the Android Sharesheet with
              text, a link and a subject, and says where it went when the platform tells. On iPad the sheet points at the
              Share button.
            </>,
            <>
              <A href="/docs/components/review">Review</A> asks StoreKit or Google Play for the rating prompt. The docs
              and the demo explain the quotas (Apple shows it at most three times a year) and why it never belongs behind a
              Rate button.
            </>,
          ]}
        />
        <P>
          The iOS switch, segmented control, stepper, swipe row, sheet and QR scanner, and the Android switch, swipe to
          dismiss row, time picker and QR scanner, play the haptic their platform plays. Each takes{" "}
          <Code>.haptics(false)</Code>, and <Code>haptics::set_enabled</Code> turns them off for the whole app.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-24",
    title: "Hot reload on Android",
    summary:
      "apps/android/dev.sh runs the Android gallery with hot reload: save a file in registry/ and the app on the emulator updates in place, keeping its state.",
    body: (
      <>
        <P>
          <Code>apps/android/dev.sh</Code> runs the Android gallery under <Code>dx serve --hot-patch</Code>, as its own
          app <Code>com.hyuskui.gallery.dev</Code> next to the gallery from <Code>run-emulator.sh</Code>. Edit a demo or
          a component in <Code>registry/</Code> and the running app redraws with the change in about ten seconds, with
          selections and other state kept.
        </P>
        <P>
          GPUI 0.3.0 leaves Android out of its hot reload platforms, so <Code>apps/android</Code> takes GPUI from{" "}
          <A href="https://github.com/hyuskui/gpui/tree/android-hot-reload-v0.3.0">hyuskui/gpui</A>: v0.3.0 with Android
          added. The registry and the published crates still use GPUI from crates.io.
        </P>
        <P>
          Hot reload isn&apos;t authenticated: during a <Code>dx serve</Code> session, a malicious app on the same
          device could send the app code to run. Use it in debug builds on a development device only, not one
          with apps you don&apos;t trust. GPUI and <Code>dev.sh</Code> refuse the cases they can detect; see{" "}
          <A href="/docs/cli#hot-reload">Hot Reload</A>.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-24",
    title: "Secure storage and biometric unlock",
    summary:
      "One API for secrets over the iOS Keychain and the Android Keystore, readable only after Face ID or a fingerprint when you ask, with lock screens for both sets.",
    body: (
      <>
        <P>
          <A href="/docs/components/secure-storage">Secure storage</A> keeps secrets with <Code>set</Code>,{" "}
          <Code>get</Code> and <Code>delete</Code>, on this device only. Store an item with{" "}
          <Code>Protection::Biometrics</Code> and the key itself refuses to open it until the Secure Enclave or the TEE has
          seen the match, not just a prompt that came first. <Code>availability</Code> says whether Face ID, Touch ID or a
          fingerprint is ready, and <Code>authenticate</Code> shows the prompt on its own. The docs spell out what is
          hardware-backed, what survives a reinstall or a backup, and what invalidates a key.
        </P>
        <List
          items={[
            <>
              <A href="/docs/ios/keychain">Keychain</A> stores generic passwords readable only while the iPhone is unlocked,
              with <Code>.biometryCurrentSet</Code> or <Code>.userPresence</Code> for protected ones, through a small Swift
              file.
            </>,
            <>
              <A href="/docs/android/keystore">Keystore</A> seals values with AES-256-GCM under keys in StrongBox or the TEE,
              and unwraps protected ones only inside BiometricPrompt. A new fingerprint invalidates them.
            </>,
            <>
              The <A href="/docs/ios/biometric-lock">iOS</A> and <A href="/docs/android/biometric-lock">Android</A>{" "}
              Biometric Lock screens unlock with Face ID or a fingerprint and say plainly when it&apos;s locked out, not set
              up, or invalidated.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-24",
    title: "Debug builds of the Android gallery run on the emulator",
    summary:
      "Debug builds of the Android gallery no longer crash at launch on the Android emulator, so run-emulator.sh works without RELEASE=1.",
    body: (
      <P>
        With debug assertions on, wgpu names every Vulkan object, and the Android emulator&apos;s Vulkan driver crashed
        doing it as the gallery started. <Code>apps/android/Cargo.toml</Code> now builds <Code>wgpu-types</Code>{" "}
        without debug assertions, so debug builds run there and <Code>./run-emulator.sh</Code> works without{" "}
        <Code>RELEASE=1</Code>. Copy the same profile override into your own app if its debug builds crash on the
        emulator.
      </P>
    ),
  },
  {
    date: "2026-12-24",
    title: "No black screen when the Android gallery opens",
    summary:
      "The Android gallery now goes straight from the splash screen to its first screen, without the black window it showed while the GPU renderer started.",
    body: (
      <P>
        The Android gallery used to show a black window for a second or more between the splash screen and the gallery,
        while wgpu set up. It now keeps the splash screen up until GPUI&apos;s first frame is on screen. When Android
        redraws the window, the app waits for a fresh frame before the window is shown, so it never shows black.{" "}
        <Code>apps/android/gradle</Code> does it with a small <Code>GalleryActivity</Code>, ready to copy into your own
        app.
      </P>
    ),
  },
  {
    date: "2026-12-24",
    title: "Deep Links for iOS and Android",
    summary:
      "Open the app on a screen from a link: custom schemes, iOS Universal Links and Android App Links through one Rust callback, with a router that turns down links it wasn't told about.",
    body: (
      <>
        <P>
          <A href="/docs/components/deep-links">Deep Links</A> hands every link the app is opened with to one callback,
          the link that launched it included: <Code>myapp://product/42</Code>, or an <Code>https://</Code> address on your
          domain. A <Code>Router</Code> matches paths such as <Code>/product/:id</Code> and takes only the schemes,
          domains and paths you list. It decodes each segment once and turns down anything it doesn&apos;t expect: an
          encoded slash, a <Code>..</Code>, a port or user name, plain <Code>http:</Code>.
        </P>
        <List
          items={[
            <>
              iOS needs no native code: GPUI&apos;s iOS platform already passes on the scene&apos;s links. The page covers
              the Info.plist scheme, the Associated Domains entitlement and the apple-app-site-association file.
            </>,
            <>
              <A href="/docs/android/deep-links">Android</A> receives links in a small activity that never shows a window,
              so it works with any GPUI activity. The page covers the intent filters, assetlinks.json and checking
              verification with <Code>pm get-app-links</Code>.
            </>,
            <>
              Both galleries open a demo from a link, such as <Code>hyuskui://demo/ios/paywall</Code>. The Deep Links demo
              pushes a product page onto the navigation stack, with Back leading to the shop.
            </>,
            <>
              <A href="/docs/ios/nav-stack">Navigation Stack</A> gains <Code>push_from_root</Code>, for a page
              that should sit straight above the first one.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-24",
    title: "QR Scanner for iOS and Android",
    summary:
      "A camera view that reads QR codes, for the iOS and Android sets. The brackets snap to the code and a sheet says what it reads, naming an Ethereum address as one.",
    body: (
      <>
        <P>
          The QR Scanner opens the camera for one job, reading QR codes; nothing is recorded or saved. Corner brackets
          wait in the middle, then tilt and snap to the code they find, and a sheet shows what it says. An Ethereum address
          or an <Code>ethereum:</Code> payment link is titled as one, with its checksummed address and Use Address.
          Before the system asks for the camera, a page says what it&apos;s for; if the answer is no, the scanner says the
          camera is off and opens Settings.
        </P>
        <List
          items={[
            <>
              <A href="/docs/ios/qr-scanner">iOS</A> reads codes with AVFoundation through a small Swift file, like
              StoreKit.
            </>,
            <>
              <A href="/docs/android/qr-scanner">Android</A> reads them with Camera2 and the ZXing decoder, with no Google
              Play services.
            </>,
            <>
              <A href="/docs/crypto-elements/onchain">Onchain</A> gains <Code>payment_address</Code>, which reads the
              address from a bare address or an EIP-681 link and rejects a bad checksum.
            </>,
          ]}
        />
        <P>
          Both draw the camera inside GPUI. In the browser previews a drawn sample code stands in for the camera.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-24",
    title: "Hot reload in the iOS gallery",
    summary:
      "The iOS gallery now hot reloads on the iOS Simulator: save a component in registry/ and the running app redraws with it.",
    body: (
      <P>
        In the repository, <Code>apps/ios/dev.sh</Code> opens the iOS gallery, or one demo, on the Simulator with{" "}
        <A href="/docs/cli#hot-reload">hot reload</A>. Save a file in <Code>registry/</Code> and the running app redraws with
        it, keeping its state.
      </P>
    ),
  },
  {
    date: "2026-12-24",
    title: "StoreKit, Play Billing and Stripe behind the paywalls",
    summary:
      "The paywalls and checkout card now connect to the real stores: StoreKit 2 on iOS, Google Play Billing 9 on Android and Stripe Checkout on desktop and the web, each installed with one line.",
    body: (
      <>
        <P>
          Each store plugs into the same purchase API as the demo store, so the screens don&apos;t change. Install the
          one for your platform at startup and the paywall loads its real prices, opens the store&apos;s own purchase
          sheet and restores what the buyer owns. At launch each store checks quietly what the buyer already has, so a
          subscriber opens the app subscribed.
        </P>
        <List
          items={[
            <>
              <A href="/docs/ios/storekit">StoreKit</A>: StoreKit 2 through a small Swift file your build script
              compiles. It verifies and finishes transactions, including renewals that arrive later.
            </>,
            <>
              <A href="/docs/android/play-billing">Play Billing</A>: Google Play Billing Library 9.2.1 through a Java
              helper and JNI. It acknowledges purchases so Play doesn&apos;t refund them.
            </>,
            <>
              <A href="/docs/components/stripe-checkout">Stripe Checkout</A>: talks to your server, never to Stripe with a
              key. Desktop opens Checkout in the browser and waits; the web goes to Checkout and comes back paid. The page
              includes a server with the webhook that grants access.
            </>,
          ]}
        />
        <P>
          Each page also says what to set up in App Store Connect, the Play Console or Stripe before purchases go through.
          The paywalls now hide their billing fine print until a plan has loaded.
        </P>
        <P>
          If the store can&apos;t be reached at launch, the ownership check tries twice more, and the paywall&apos;s Try
          again checks once more, so a subscriber isn&apos;t offered plans they already pay for. On Android, a request
          that was waiting when Play disconnected now fails instead of loading forever. Prices group their thousands,
          so a monthly price reads &quot;₩3,333&quot;, not &quot;₩3333&quot;.
        </P>
        <P>
          The Android paywall no longer opens on Try again. Just after launch, Play can drop the first requests and
          connect a moment later, so plan and ownership lookups now run again, up to three times, before failing.
          Purchases are never repeated.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-23",
    title: "Paywalls and Stripe checkout",
    summary:
      "Paywall screens for iOS and Android and a Stripe Checkout card for desktop and the web, all driven by one purchase API with a demo store.",
    body: (
      <>
        <P>
          A new <Code>payments</Code> module gives every platform the same purchase API. You install a store once,
          and a <Code>PurchaseFlow</Code> loads the products, buys the selected one and restores earlier purchases.
          Prices, the saving and the button label come from the store. Until real products exist, a demo store answers
          instead: purchased, pending, cancelled, declined or offline.
        </P>
        <List
          items={[
            <>
              <A href="/docs/android/paywall">Android Paywall</A>: a full-screen Material page with a card per plan,
              Subscribe and Restore purchases. Back closes it.
            </>,
            <>
              <A href="/docs/ios/paywall">iOS Paywall</A>: a full-screen cover with the plans in a grouped list, plus
              Restore Purchases, Terms and Privacy links.
            </>,
            <>
              <A href="/docs/components/checkout">Checkout</A>: pick a plan and see the total, pay on Stripe&apos;s
              page, and the card waits until the payment is confirmed.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-23",
    title: "Six more Android components",
    summary:
      "Six new Android components: Date Picker, Time Picker, Menu, Tooltip, Carousel and Badge. Dialog and Navigation Bar now share their surface and badges with them.",
    body: (
      <>
        <P>
          The <A href="/docs/android">Android set</A> grows from seven components to thirteen, each tried on the
          emulator by touch, in light and dark:
        </P>
        <List
          items={[
            <>
              <A href="/docs/android/date-picker">Date Picker</A>: a month grid with today outlined. Change month with
              the arrows or a swipe, or pick a year from the list. Days you can&apos;t choose are greyed out.
            </>,
            <>
              <A href="/docs/android/time-picker">Time Picker</A>: drag the hand or tap an hour, and it moves on to the
              minutes. 12-hour time has AM and PM; 24-hour time puts 12 to 23 on an inner ring.
            </>,
            <>
              <A href="/docs/android/menu">Menu</A>: opens from its button, with icons, dividers, a selected choice and
              disabled items. A choice, a tap outside or Back closes it.
            </>,
            <>
              <A href="/docs/android/tooltip">Tooltip</A>: a long press shows a plain label that hides by itself, or a
              rich tooltip with an action. Near the status bar it opens below.
            </>,
            <>
              <A href="/docs/android/carousel">Carousel</A>: Material&apos;s multi-browse layout. Large, medium and
              small tiles change size as you swipe, and it settles on a tile.
            </>,
            <>
              <A href="/docs/android/badge">Badge</A>: a dot, or a count that becomes &ldquo;999+&rdquo;, placed on an
              icon. The Navigation Bar uses it for its badges.
            </>,
          ]}
        />
        <P>
          The pickers have no keyboard entry yet, because the Android set has no text field. Their dialog surface is
          now shared with <A href="/docs/android/dialog">Dialog</A>, and Top App Bar actions can hold a menu or a
          tooltip.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-22",
    title: "Android",
    summary:
      "An Android set of seven Material 3 Expressive components: List, Top App Bar, Navigation Bar, Bottom Sheet, Dialog, Switch and Swipe to Dismiss. GPUI has no Android backend yet, so it runs on gpui-mobile.",
    body: (
      <>
        <P>
          The <A href="/docs/android">Android set</A> is to Android what the iOS set is to iPhone: Material 3 Expressive
          shapes and color roles, Roboto, 48dp touch targets, Back that closes a sheet or dialog, and rows you swipe
          away. Add them with <Code>cargo hyuskui add android/&lt;name&gt;</Code>.
        </P>
        <List
          items={[
            <>
              <A href="/docs/android/list">List</A> and <A href="/docs/android/switch">Switch</A>: rows in rounded groups,
              with icons, avatars and a trailing switch whose thumb grows when pressed.
            </>,
            <>
              <A href="/docs/android/top-app-bar">Top App Bar</A>: the large title shrinks into the bar as the page
              scrolls. <A href="/docs/android/navigation-bar">Navigation Bar</A>: a pill under the current place, and
              badges.
            </>,
            <>
              <A href="/docs/android/bottom-sheet">Bottom Sheet</A> and <A href="/docs/android/dialog">Dialog</A>, which
              close on Back, a tap outside or, for the sheet, a drag down.
            </>,
            <>
              <A href="/docs/android/swipe-to-dismiss">Swipe to Dismiss</A>: an action pulls out from the row&apos;s edge,
              and a snackbar offers Undo.
            </>,
          ]}
        />
        <P>
          GPUI does not support Android yet, so the set runs on{" "}
          <A href="https://github.com/itsbalamurali/gpui-mobile">gpui-mobile</A>, a community platform layer for GPUI 0.3
          that draws with wgpu on Vulkan or GL ES. It replaces the earlier plan to use Jetpack Compose.{" "}
          <Code>apps/android</Code> runs every demo on a phone or the emulator.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-21",
    title: "Theme Provider",
    summary:
      "A new Theme Provider component: light, dark or system mode for the whole app, following the OS as it changes, with your own themes and shadcn's mode toggle.",
    body: (
      <>
        <P>
          <A href="/docs/components/theme-provider">Theme Provider</A> does for a GPUI app what{" "}
          <Code>next-themes</Code> does for shadcn/ui. Add it with <Code>cargo hyuskui add theme_provider</Code>.
        </P>
        <List
          items={[
            <>
              <Code>ThemeProvider::new(ThemeMode::System).install(cx)</Code> picks Light, Dark or System at startup.
              Call <Code>follow_system_appearance</Code> in each window and System switches when the OS does, or when{" "}
              <Code>prefers-color-scheme</Code> changes in the browser.
            </>,
            <>
              <Code>set_theme_mode</Code> switches from any control and redraws every window. <Code>theme_mode</Code> and{" "}
              <Code>is_dark</Code> read it back, and <Code>on_change</Code> lets you save the choice.
            </>,
            <>
              <Code>ModeToggle</Code> is shadcn&apos;s mode toggle: a sun or moon button with a menu of Light, Dark and
              System. <Code>show_selection</Code> marks the chosen mode.
            </>,
            <>
              <Code>.light(...)</Code> and <Code>.dark(...)</Code> take your own themes, and installing a provider again
              restyles the running app. <A href="/docs/theming">Theming</A> now shows the provider.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-19",
    title: "GPUI 0.3 and Hot Reload",
    summary:
      "hyuskui now builds on GPUI 0.3 from crates.io instead of a pinned Zed commit, and works with GPUI's hot reload. Inputs with a larger font size no longer cut off their text.",
    body: (
      <>
        <P>
          GPUI 0.3 is published on crates.io, so <A href="/docs/installation">Installation</A> is two ordinary dependency lines.
          No git pin. GPUI 0.3 needs a recent Rust (hyuskui is tested with 1.100), so run{" "}
          <Code>rustup update stable</Code> first.
        </P>
        <List
          items={[
            <>
              <A href="/docs/cli#hot-reload">Hot Reload</A>: save a component, your theme or a view and the running window
              redraws with it, keeping its state.
            </>,
            <>
              To move an existing app to 0.3, change the two lines in <Code>Cargo.toml</Code>, then end{" "}
              <Code>cx.open_window(...)</Code> with <Code>.detach_and_log_err(cx)</Code> instead of{" "}
              <Code>.unwrap()</Code>. It now returns a task.
            </>,
            <>
              <A href="/docs/components/input">Input</A>: with <Code>font_size</Code> above the default, the line stayed
              20px tall and cut off the tails of letters like g and y. The line and the field now grow with the text.
              Run <Code>cargo hyuskui diff input</Code> to see the fix against your copy. A new Sizes example shows it.
            </>,
            <>
              <A href="/docs/crypto-elements/swap-card">Swap Card</A>: the button between the two amounts is no longer
              half hidden.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-12",
    title: "Sound",
    summary:
      "A new Sound component: 19 short interface cues synthesized on the fly, with app-wide volume, a mute toggle and slider ticks.",
    body: (
      <>
        <P>
          <A href="/docs/components/sound">Sound</A> gives controls a short audio cue: a tap for a press, a rise and fall
          for a toggle, two notes up for success. Each cue is a few oscillators, a filter and an envelope rendered to
          samples when it plays, so there are no audio files to ship.
        </P>
        <List
          items={[
            <>
              <Code>Sound::Success.play(cx)</Code> from any handler, or <Code>.sound(Sound::Select)</Code> on any
              element to play when it is pressed.
            </>,
            <>
              <Code>row_pitch</Code>, <Code>digit_pitch</Code> and <Code>value_pitch</Code> pitch menu rows, code
              digits and slider values apart, and <Code>SliderSound</Code> ticks through a drag.
            </>,
            <>
              <Code>set_sound_volume</Code>, <Code>set_sound_muted</Code> and the <Code>SoundToggle</Code> button
              apply to every cue in the app.
            </>,
            <>
              Plays through Web Audio in the browser, AudioToolbox on macOS, <Code>PlaySound</Code> on Windows and
              PulseAudio on Linux, with no new crates.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-12",
    title: "Fewer Redraws",
    summary:
      "Components that kept the window redrawing while nothing changed now let it rest: the live Order Book, Navigation Menu, Trace, Input OTP, Code Block and QR Code. Radar chart tooltips now follow the hovered spoke.",
    body: (
      <>
        <P>
          GPUI redraws the whole window whenever anything asks for a frame, so one element that keeps asking slows
          every view around it. An audit of every component removed the cases that did so while idle:
        </P>
        <List
          items={[
            <>
              The live <Code>OrderBook</Code> fades its LIVE dot in and out like spectrum-ui&apos;s, stepped 20 times a
              second instead of every frame, and its ticker stops when <Code>live</Code> is turned off.
            </>,
            <>
              <A href="/docs/components/navigation-menu">Navigation Menu</A> no longer redraws forever after you
              switch between open panels.
            </>,
            <>
              <A href="/docs/components/trace">Trace</A> spins its icons the way{" "}
              <A href="/docs/components/spinner">Spinner</A> does, without rendering the view again each frame.
            </>,
            <>
              <A href="/docs/components/input-otp">Input OTP</A> blinks its caret on a timer, animating only the
              fades. <Code>TextInput</Code> stops blinking while its window is in the background.
            </>,
            <>
              <A href="/docs/components/code-block">Code Block</A> and{" "}
              <A href="/docs/components/qr-code">QR Code</A> keep their highlighting and encoded symbol between
              redraws.
            </>,
            <>
              Hover Card, Message Scroller and the iOS nav stack no longer refresh the window on every scroll. A
              scroll that moved nothing no longer stops the next hover from opening a Hover Card.
            </>,
            <>
              <A href="/charts/radar">Radar charts</A> show their tooltip as Recharts does: only inside the radar,
              10px past the hovered spoke at the pointer&apos;s distance, flipped to stay in the chart and gliding
              between spokes.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-04",
    title: "App Menu and System Notification",
    summary:
      "Two components for desktop apps: App Menu puts your menus in the macOS menu bar, and System Notification posts to the operating system's notification center.",
    body: (
      <>
        <P>
          <A href="/docs/components/app-menu">App Menu</A> builds the File, Edit and View menus from your actions. On
          macOS, <Code>set_app_menus</Code> installs them in the system menu bar, with their shortcuts bound and shown,
          Cut, Copy and Paste wired to the system&apos;s own commands, and items greyed out while nothing handles them. Where
          there is no system menu bar, <Code>AppMenubar</Code> draws the same menus with the{" "}
          <A href="/docs/components/menubar">Menubar</A>.
        </P>
        <P>
          <A href="/docs/components/system-notification">System Notification</A> posts to the notification center on
          macOS, Windows and Linux, with buttons, replacing by tag, and clicks routed back to{" "}
          <Code>on_notification_response</Code>. Where the system can&apos;t show it, such as on the web or a macOS binary
          run outside an app bundle, <Code>notify</Code> shows a <A href="/docs/components/toast">Toast</A> instead.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-04",
    title: "Seven new Crypto Elements: passkey accounts to an explorer",
    summary:
      "Crypto Elements grows to 24 patterns covering the whole transaction flow: passkey accounts, recovery-phrase backup, receive with a QR code, an ETH send form, Bitcoin coin control, review before broadcast and a transaction explorer.",
    body: (
      <>
        <H3>Crypto Elements</H3>
        <List
          items={[
            <>
              <A href="/docs/crypto-elements/passkey">Passkey</A> creates or restores EVM and Solana accounts with one
              passkey prompt and keeps a signing session with a countdown. <A href="/docs/crypto-elements/create-wallet">Create Wallet</A>{" "}
              is the recovery-phrase path: reveal, confirm three words, and a warning if backup is skipped.
            </>,
            <>
              <A href="/docs/crypto-elements/receive">Receive</A> shows a QR code with an EIP-681, Solana Pay or BIP-21
              link for the chosen network, the full address with its ends in bold, and an optional requested amount.
            </>,
            <>
              <A href="/docs/crypto-elements/send-form">Send Form</A> resolves a pasted address or a name, flags a
              first-time recipient and a bad EIP-55 checksum, and offers three fee speeds. Max leaves room for the fee.
            </>,
            <>
              <A href="/docs/crypto-elements/coin-control">Coin Control</A> sends Bitcoin by picking whole coins,
              automatically or by hand, with a fee rate in sat/vB. It shows any shortfall in sats, folds dust change
              into the fee, and reviews the unsigned PSBT&apos;s inputs and outputs.
            </>,
            <>
              <A href="/docs/crypto-elements/review-transaction">Review Transaction</A> leads with the simulated
              balance changes and warns about new recipients, unlimited approvals and reverted simulations. Risky sends
              confirm with press and hold.
            </>,
            <>
              <A href="/docs/crypto-elements/tx-scanner">Transaction Scanner</A> searches an address, name, block or hash,
              lists transactions with decoded methods, expands each into its inputs and token transfers, and shows new
              transactions as they arrive. Solana rows show instructions; Bitcoin rows show inputs and outputs.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-04",
    title: "Coin and chain icons, Address, Token Amount and QR Code",
    summary:
      "Nine new components for wallets: coin, chain and asset icons, an address with copy, a token amount field, transaction hashes, a chain model for EVM, Solana and Bitcoin, and a QR code from hyuskui's own encoder.",
    body: (
      <>
        <H3>Components</H3>
        <List
          items={[
            <>
              <A href="/docs/components/coin-icon">Coin Icon</A> and{" "}
              <A href="/docs/components/chain-icon">Chain Icon</A> draw the major coins and chains on their brand
              colors, from Simple Icons (CC0) and web3icons (MIT). <A href="/docs/components/asset-icon">Asset Icon</A>{" "}
              puts the chain as a badge on the coin, so USDC on Base reads differently from USDC on Ethereum.
            </>,
            <>
              <A href="/docs/components/address">Address</A> shows an identicon, a name, the truncated address and a
              copy button, with the full address on hover. It recognizes EVM, Solana and Bitcoin addresses.
            </>,
            <>
              <A href="/docs/components/token-amount">Token Amount</A> is an amount field that knows its token&apos;s
              decimals and balance, with Max and a fiat estimate. <A href="/docs/components/tx-hash">Tx Hash</A>{" "}
              shortens a hash, links to the explorer and shows the transaction&apos;s status.
            </>,
            <>
              <A href="/docs/components/chains">Chains</A> holds 18 chains with their CAIP-2 ids, native coins and
              explorer links.
            </>,
            <>
              <A href="/docs/components/qr-code">QR Code</A> encodes with <Code>hyuskui-qrcode</Code>, a QR encoder
              with no dependencies that hyuskui maintains, so a payment address never passes through third-party
              code.
            </>,
          ]}
        />
        <H3>Onchain</H3>
        <P>
          <A href="/docs/components/onchain">Onchain</A> now implements Keccak-256 itself and no longer needs the{" "}
          <Code>sha3</Code> crate.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-04",
    title: "MCP Server",
    summary:
      "A hosted MCP server at ui.hyuskui.com/mcp lets AI assistants search the registry and read any component's API, examples and install command.",
    body: (
      <>
        <P>
          Connect Claude Code, Codex, Cursor or VS Code to <Code>https://ui.hyuskui.com/mcp</Code> and your assistant
          can look up hyuskui as it works. Nothing to install, and no account:
        </P>
        <List
          items={[
            <>
              <Code>search</Code> finds components, iOS components, AI and Crypto Elements, blocks and charts.
            </>,
            <>
              <Code>get_component</Code> returns the API, example and <Code>cargo hyuskui add</Code> command.
            </>,
            <>
              <Code>get_example</Code> returns the full source of a pattern, block or chart.
            </>,
            <>
              <Code>get_setup</Code> returns the project setup and CLI guide from the{" "}
              <A href="/docs/skills">skill</A>.
            </>,
          ]}
        />
        <P>
          It&apos;s read-only and built from the same registry as this site. See <A href="/docs/mcp">MCP Server</A>{" "}
          to connect.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-03",
    title: "iOS: Controls",
    summary:
      "Eight more iOS components: Button, Text Field, Alert, Segmented Control, Slider, Stepper, Progress View and Activity Indicator.",
    body: (
      <>
        <P>
          The <A href="/docs/ios">iOS set</A> gains the everyday controls, each built the iOS way rather than as a
          resized desktop component:
        </P>
        <List
          items={[
            <>
              <A href="/docs/ios/button">Button</A> in the four SwiftUI styles and three sizes, and{" "}
              <A href="/docs/ios/text-field">Text Field</A> and Text View for forms, with a clear button.
            </>,
            <>
              <A href="/docs/ios/alert">Alert</A>, <A href="/docs/ios/segmented-control">Segmented Control</A>,{" "}
              <A href="/docs/ios/slider">Slider</A> and <A href="/docs/ios/stepper">Stepper</A>.
            </>,
            <>
              <A href="/docs/ios/progress-view">Progress View</A> and{" "}
              <A href="/docs/ios/activity-indicator">Activity Indicator</A>.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-03",
    title: "Touch Input for Desktop and Web Components",
    summary:
      "The desktop and web components now answer a finger, for the web build in Safari on an iPhone or iPad. The mouse works as before.",
    body: (
      <>
        <P>
          GPUI&apos;s web backend turns fingers into the same touch gestures as iOS, so the components now handle them.
          They keep their desktop look, and these handlers only fire for a finger:
        </P>
        <List
          items={[
            <>
              <A href="/docs/components/slider">Slider</A>: dragging a finger on the track sets the value instead of
              scrolling the page.
            </>,
            <>
              <A href="/docs/components/resizable">Resizable</A>: each handle gets a 44pt strip for a finger.
            </>,
            <>
              <A href="/docs/components/carousel">Carousel</A>: swipe between slides.
            </>,
            <>
              <A href="/docs/components/context-menu">Context Menu</A>: a long press opens it, as a right-click does.
            </>,
            <>
              <A href="/docs/components/hover-card">Hover Card</A>: a tap toggles it, since a finger has no hover.
            </>,
            <>
              Modals and the <A href="/docs/components/drawer">Drawer</A> keep clear of the screen&apos;s safe areas,
              and ten demos shrink to fit a phone.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-03",
    title: "iOS Components",
    summary:
      "A touch-first set for iPhone, built in GPUI: List, Navigation Stack, Tab Bar, Sheet, Switch, Swipe Row and Action Sheet.",
    body: (
      <>
        <P>
          The desktop and web components are made for a mouse. The new <A href="/docs/ios">iOS set</A> is made for a
          finger: 44pt touch targets, Apple&apos;s type scale, and the gestures people expect. It runs on GPUI&apos;s
          native iOS backend and reads the same theme.
        </P>
        <List
          items={[
            <>
              <A href="/docs/ios/list">List</A> and <A href="/docs/ios/switch">Switch</A>: grouped Settings-style rows
              with icon tiles, values and the iOS toggle.
            </>,
            <>
              <A href="/docs/ios/nav-stack">Navigation Stack</A>: large titles that scroll into the bar, push and pop,
              and the swipe from the edge to go back.
            </>,
            <>
              <A href="/docs/ios/tab-bar">Tab Bar</A>, <A href="/docs/ios/sheet">Sheet</A> with medium and large
              detents, <A href="/docs/ios/swipe-row">Swipe Row</A> and <A href="/docs/ios/action-sheet">Action Sheet</A>
              .
            </>,
            <>
              Add them with <Code>cargo hyuskui add ios/&lt;name&gt;</Code>. Each page shows the component live in an
              iPhone frame next to a screenshot from the iOS Simulator.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-02",
    title: "Site: Star on GitHub and Smaller Fixes",
    summary:
      "A Star on GitHub button with the star count, Installation first in the docs, and fixes to Create, LP Position Range and the previews.",
    body: (
      <List
        items={[
          <>
            The homepage has a Star on GitHub button with the live star count, and the header&apos;s GitHub link shows
            the count too. The Pre-release tag is gone; while hyuskui is 0.x, component APIs can still change.
          </>,
          <>The docs sidebar lists Installation before Components.</>,
          <>
            <A href="/create">Create</A>: a click outside an open picker closes it.
          </>,
          <>
            <A href="/docs/crypto-elements/lp-range">LP Position Range</A> no longer has the Move price demo button.
          </>,
          <>
            The <A href="/docs/skills">Skills</A> copy-prompt buttons show the Claude Code, Codex and Cursor logos, and
            the docs page keeps scrolling while a toast is up.
          </>,
        ]}
      />
    ),
  },
  {
    date: "2026-12-02",
    title: "CLI: A Link to Star hyuskui",
    summary: "After your first init or add, cargo hyuskui prints a link to star hyuskui/ui on GitHub, once.",
    body: (
      <P>
        After your first <Code>cargo hyuskui init</Code> or <Code>add</Code>, the CLI prints one line with a link to star
        hyuskui/ui on GitHub, and <Code>cargo hyuskui --help</Code> ends with it. The line shows once per machine and
        never in CI or without a terminal; the CLI never stars anything itself. See the <A href="/docs/cli">CLI page</A>.
      </P>
    ),
  },
  {
    date: "2026-12-02",
    title: "Shimmer and Scroll Fade",
    summary:
      "Two new components from shadcn's utils: Shimmer sweeps a highlight across text, and Scroll Fade fades the edges of a scrolling region.",
    body: (
      <>
        <P>
          <A href="/docs/components/shimmer">Shimmer</A> sweeps a highlight across text while something is still
          streaming, taken from the text&apos;s own color. It sets its duration and spread, sweeps once or in reverse,
          tints the band with a color, and holds still with reduced motion. Marker and Trace now shimmer with it.
        </P>
        <P>
          <A href="/docs/components/scroll-fade">Scroll Fade</A> fades the edges of a scroll area toward the content
          left to scroll to: the top fades once you scroll, the bottom until you reach the end, and content that fits
          doesn&apos;t fade. It fades both edges, either side or one edge, at a size you choose.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-02",
    title: "LP Position Range: Token Sides and Single-Sided Positions",
    summary:
      "LP Position Range colors the ETH and USDC sides of the range, and shows in or out of range apart from which tokens the position holds.",
    body: (
      <>
        <P>
          <A href="/docs/crypto-elements/lp-range">LP Position Range</A> names the base token (ETH) and the quote token
          (USDC). Inside the range, the bars below the current price are USDC and the bars above it are ETH, in two
          chart colors with a legend.
        </P>
        <P>
          The card shows two badges: In range or Out of range, then what the position holds: ETH only, USDC only or ETH
          + USDC. A price on either bound counts as in range, so a position at its max price reads In range and USDC
          only. Holding one token is a normal single-sided position, so neither badge is styled as an error.
        </P>
        <P>
          The Crypto Elements pages no longer list <Code>cargo add sha3</Code> as a separate step:{" "}
          <Code>cargo hyuskui add</Code> already adds the crate.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-02",
    title: "Previews: Toasts Float, Onchain in Crypto Elements",
    summary:
      "Toasts in a preview show in the page's corner without freezing the page, demos replay from one button, and Onchain moves to Crypto Elements.",
    body: (
      <>
        <P>
          A toast in a docs preview now shows in the bottom-right corner of the page, and the page keeps scrolling and
          clicking while it is up. Before, it covered the page until the toast closed. Stacked toasts keep their
          rounded tops.
        </P>
        <P>
          Every demo replays from the button in the preview&apos;s corner; the Replay, Reset and Start over buttons
          inside demos are gone, and the AI Elements demos play when the page opens. Chat fits its frame again,
          Confirmation opens on the approval card, Message rises in and Inline Citation types its reply.
        </P>
        <P>
          <A href="/docs/crypto-elements/onchain">Onchain</A> is now under Crypto Elements, with its API reference.{" "}
          <A href="/docs/crypto-elements/lp-range">LP Position Range</A> names the base and quote tokens.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-02",
    title: "Docs: Breadcrumbs",
    summary: "Every docs page now shows where it sits, like Docs > AI Elements > Chat, with links back to each section.",
    body: (
      <P>
        Every docs page shows a breadcrumb above its title, such as Docs &gt; Components &gt; Button or Docs &gt; Crypto
        Elements &gt; LP Position Range. Each part links back to its section&apos;s page.
      </P>
    ),
  },
  {
    date: "2026-12-02",
    title: "Figma Plugin: Custom Colors and a How-To",
    summary:
      "hyuskui create can now use any color for the base, theme and chart colors, and the Figma page explains how to use the file and the plugin.",
    body: (
      <>
        <P>
          <A href="https://github.com/hyuskui/figma-create">hyuskui create</A> has a color picker on Base color, Theme and
          Chart color. A custom theme color becomes the primary color as picked, with a lighter shade in dark mode when
          it would be hard to see. A custom base color tints the grays with its hue, and a custom chart color becomes
          five shades.
        </P>
        <P>
          The <A href="/docs/figma">Figma page</A> now walks through getting the file, running the plugin, switching
          light and dark, and moving a theme between Figma and Create.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-02",
    title: "Figma: /create's Preview in the Design File",
    summary:
      "The Figma design file has a Create page with /create's dashboard preview, and the hyuskui create plugin opens it after Apply, so a new base color shows the way it does on /create.",
    body: (
      <>
        <P>
          The design file now has a <strong>Create</strong> page: the dashboard <A href="/create">Create</A> previews,
          drawn from <Code>registry/examples/create/dashboard.rs</Code> and bound to the theme variables. Base colors
          tint <Code>muted</Code>, <Code>border</Code> and the text grays, so this page, with its muted stat tiles and
          panels, is where a base color shows.
        </P>
        <P>
          The <A href="https://github.com/hyuskui/figma-create">hyuskui create</A> plugin opens the Create page after
          Apply, so the result looks like /create&apos;s preview. The plugin now lives in its own repository.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-02",
    title: "Charts Gallery Matches shadcn",
    summary:
      "All 75 cards on the charts page are ported from shadcn's sources, with Recharts' radii, margins, bar gaps and corner radii, and six new cards.",
    body: (
      <>
        <P>
          Every card on <A href="/charts">Charts</A> was re-ported from shadcn&apos;s new-york-v4 source and compared
          side by side with its live page: radial, pie, area, line, bar, tooltip and radar.
        </P>
        <H3>New in Chart</H3>
        <List
          items={[
            <>
              Radial: <Code>radii</Code>, <Code>corner_radius</Code>, <Code>backdrop</Code>, <Code>grid</Code> and{" "}
              <Code>center_layout</Code>.
            </>,
            <>
              Pie: <Code>active_halo</Code>, <Code>pie_radius</Code> and <Code>ring_radii</Code>.
            </>,
            <>
              Cartesian: <Code>y_ticks</Code>, <Code>y_axis_width</Code>, <Code>min_tick_gap</Code>,{" "}
              <Code>dot_icon</Code>, <Code>bar_radius_all</Code>, <Code>label_offset</Code> and{" "}
              <Code>cursor(false)</Code>.
            </>,
            <>
              Radar: <Code>grid_radii</Code>, <Code>angle_axis</Code> and <Code>radius_axis</Code>.
            </>,
            <>New cards: Line Dots Custom, Pie Custom Label, and Radar Grid Custom, Circle No Lines, Icons and Radius.</>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-01",
    title: "Every Component in shadcn's base-nova Style",
    summary:
      "The theme and all components now follow the base-nova style that ui.shadcn.com uses today, with every docs example ported from shadcn's source.",
    body: (
      <>
        <P>
          shadcn&apos;s docs moved from new-york to the base-nova style, and hyuskui follows. The theme uses
          shadcn&apos;s neutral colors and a 10px radius scale (<Code>radius_sm()</Code> to <Code>radius_4xl()</Code>),
          every component was re-measured against its live page, and every docs example is ported from shadcn&apos;s
          base examples.
        </P>
        <H3>Breaking changes</H3>
        <List
          items={[
            <>
              Button sizes are 24, 28, 32 and 36px: <Code>ButtonSize::Sm</Code> is now 28px. Pass{" "}
              <Code>.style(ButtonStyle::NewYork)</Code> to keep the old sizes.
            </>,
            <>
              Card, Dialog, Sidebar and Input gain a <Code>NewYork</Code> style, which the blocks and charts use
              because shadcn&apos;s /blocks and /charts still render new-york.
            </>,
            <>
              Combobox is rebuilt as a type-to-filter input with chips, and Toast follows Base UI&apos;s Toast.
            </>,
          ]}
        />
        <H3>New behavior</H3>
        <List
          items={[
            <>Menus support arrow keys, type-to-jump and submenus from the keyboard.</>,
            <>Drawers drag, swipe to dismiss and snap; dialogs and popovers can focus their first input.</>,
            <>Popovers and hover cards can overflow their docs preview frame.</>,
            <>
              <A href="/create">Create</A> uses shadcn&apos;s base colors and accents, and its <Code>theme.rs</Code>{" "}
              matches the new theme.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-01",
    title: "AI Elements, Item and Hover Card ported from shadcn",
    summary:
      "Every AI Element demo now follows shadcn's source and timing, previews use the same Geist as shadcn and grow with their content, and Item and Hover Card match shadcn's docs.",
    body: (
      <>
        <H3>AI Elements</H3>
        <P>
          All 21 <A href="/docs/ai-elements">AI Elements</A> demos are ported from shadcn&apos;s source: the same
          scripts, the same streaming pace and the same layouts, including a full agent{" "}
          <A href="/docs/ai-elements/chat">chat</A> that anchors each sent message near the top while the reply
          streams.
        </P>
        <H3>Components</H3>
        <List
          items={[
            <>
              <Code>Button</Code> adds a 28px <Code>ButtonSize::Compact</Code> for pill buttons and an opt-in{" "}
              <Code>muted()</Code>; <Code>Xs</Code> uses 12px text.
            </>,
            <>
              <Code>MessageScroller</Code> can anchor a sent message with <Code>scroll_anchor</Code>, and its jump
              button fades in and out.
            </>,
            <>
              <Code>HoverCard</Code> matches shadcn&apos;s card, animates in and out, and adds a rhea variant.
            </>,
            <>
              <Code>Item</Code> matches shadcn&apos;s sizes, with a new link demo. <Code>CodeBlock</Code> has a small
              size, and <Code>Avatar</Code> a grayscale option.
            </>,
            <>
              <Code>Trace</Code> titles truncate with kerning, so they cut at the same character as the browser.
            </>,
          ]}
        />
        <H3>Previews</H3>
        <P>
          Previews bundle Geist 1.8, the version shadcn serves, so lines wrap where shadcn&apos;s do. They grow
          with their content, load remote images, and their timers no longer run slow.
        </P>
      </>
    ),
  },
  {
    date: "2026-12-01",
    title: "Forms, AI Elements, Create and Market Charts",
    summary:
      "A form library with react-hook-form parity, 21 AI Elements for agentic interfaces, a theme builder at /create, and Order Book and Portfolio charts.",
    body: (
      <>
        <H3>Forms</H3>
        <P>
          <Code>cargo hyuskui add form</Code> adds a form library modeled on react-hook-form: validation modes, async
          and cross-field checks, field arrays, form state (valid, validating, dirty and touched) and focusing the
          first error. Every form control now takes keyboard focus with a visible ring. See{" "}
          <A href="/docs/forms">Forms</A>.
        </P>
        <H3>AI Elements</H3>
        <P>
          <A href="/docs/ai-elements">AI Elements</A> are 21 patterns for agentic interfaces, such as chain of
          thought, tool calls, plans, sources, test results and a prompt input. They are built from existing
          components, and each has its own page with a live preview.
        </P>
        <H3>Create</H3>
        <P>
          <A href="/create">Create</A> builds a theme. Pick a base color, accent, chart colors, radius and font, watch
          a live GPUI dashboard restyle, then copy the matching <Code>theme.rs</Code>.
        </P>
        <H3>Order Book and Portfolio charts</H3>
        <P>
          <Code>chart.rs</Code> gains <Code>OrderBook</Code>, a depth ladder with a spread row, hover depth and a live
          mode, and <Code>PortfolioChart</Code>, which plots value against cost basis with a drawdown strip, range
          picker and hover readout. Both are adapted from{" "}
          <A href="https://github.com/arihantcodes/spectrum-ui">spectrum-ui</A> (Apache-2.0). See the new{" "}
          <A href="/charts/orderbook">Order Book</A> and <A href="/charts/portfolio">Portfolio</A> tabs.
        </P>
        <H3>Also in this release</H3>
        <List
          items={[
            <>
              <A href="/blocks">Blocks</A> adds shadcn&apos;s five login and five signup blocks. Block code opens in
              a file tree with line numbers.
            </>,
            <>A ⌘K search palette in the site header.</>,
            <>
              <Code>TextInput</Code> has a password mode.
            </>,
            <>
              <Code>hyuskui</Code> 0.0.2 is on crates.io with a full README.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-12-01",
    title: "Open Source, cargo install and Blocks",
    summary:
      "hyuskui is open source under MIT, the CLI installs with cargo install hyuskui and runs as cargo hyuskui, and a Blocks gallery opens with 16 sidebar blocks.",
    body: (
      <>
        <P>
          hyuskui is now open source. The components, the CLI and this site live at{" "}
          <A href="https://github.com/hyuskui/ui">github.com/hyuskui/ui</A> under the MIT license.
        </P>
        <H3>cargo install hyuskui</H3>
        <P>
          The CLI is on crates.io. Install it with <Code>cargo install hyuskui</Code> and it runs as a cargo subcommand:{" "}
          <Code>cargo hyuskui init</Code>, <Code>add</Code>, <Code>list</Code> and <Code>diff</Code>. The registry is
          built into the binary, so it works offline. See the <A href="/docs/cli">CLI docs</A>.
        </P>
        <H3>Blocks</H3>
        <P>
          A new <A href="/blocks">Blocks</A> gallery shows larger pieces built from the components, starting with
          shadcn&apos;s 16 sidebar layouts.
        </P>
        <H3>Also in this release</H3>
        <List
          items={[
            <>Code Block highlights syntax per language.</>,
            <>Charts animate like Recharts: areas wipe in, lines draw along their length, and data changes morph.</>,
            <>
              An agent skill teaches AI assistants the components, the CLI and GPUI patterns. See{" "}
              <A href="/docs/skills">Skills</A>.
            </>,
            <>
              Component pages cover desktop and web together, since the same GPUI code draws both.{" "}
              <A href="/docs/ios">iOS</A> and <A href="/docs/android">Android</A> get their own pages for their own
              native components.
            </>,
            <>The registry now has 64 components.</>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-11-30",
    title: "Charts and Data Table",
    summary:
      "Native GPUI charts (area, bar, line, pie, radar and radial) with a gallery of 65 examples, plus a sortable, filterable Data Table.",
    body: (
      <>
        <P>
          Charts are drawn natively by GPUI, with no JavaScript. <Code>cargo hyuskui add chart</Code> adds{" "}
          <Code>Chart</Code> for area, bar and line charts, along with <Code>PieChart</Code>, <Code>RadarChart</Code>{" "}
          and <Code>RadialChart</Code>. They come with axes, legends and tooltips.
        </P>
        <P>
          The <A href="/charts">charts gallery</A> has 65 examples across the Area, Bar, Line, Pie, Radar, Radial and
          Tooltips tabs. Open one and copy its code.
        </P>
        <H3>Data Table</H3>
        <P>
          <A href="/docs/components/data-table">Data Table</A> is a table you can sort, filter, select rows in and
          page through.
        </P>
      </>
    ),
  },
  {
    date: "2026-11-30",
    title: "Chat Components",
    summary:
      "Seven components for chat and agent interfaces: Message, Bubble, Marker, Attachment, Trace, Message Scroller and Questionnaire.",
    body: (
      <>
        <P>Seven components for chat and agent interfaces:</P>
        <List
          items={[
            <>
              <A href="/docs/components/message">Message</A>: a conversation row with avatar, header and footer.
            </>,
            <>
              <A href="/docs/components/bubble">Bubble</A>: a framed message surface with variants and reactions.
            </>,
            <>
              <A href="/docs/components/marker">Marker</A>: an inline status, a note, or a labeled separator.
            </>,
            <>
              <A href="/docs/components/attachment">Attachment</A>: a file card with media, upload state and actions.
            </>,
            <>
              <A href="/docs/components/trace">Trace</A>: the steps an agent takes, each with a status and expandable
              detail.
            </>,
            <>
              <A href="/docs/components/message-scroller">Message Scroller</A>: a transcript that follows new
              messages.
            </>,
            <>
              <A href="/docs/components/questionnaire">Questionnaire</A>: a multi-step form with choices, shortcuts
              and validation.
            </>,
          ]}
        />
      </>
    ),
  },
  {
    date: "2026-11-30",
    title: "Introducing hyuskui",
    summary:
      "Copy-and-own UI components for GPUI, Zed's Rust UI framework, in the spirit of shadcn/ui. The previews on this site are the real components compiled to WebAssembly.",
    body: (
      <>
        <P>
          hyuskui is a set of UI components for <A href="https://github.com/zed-industries/zed/tree/main/crates/gpui">GPUI</A>, the GPU-accelerated Rust UI
          framework behind Zed. Like shadcn/ui, it isn&apos;t a library you depend on: the CLI copies each
          component&apos;s source into your project, and from then on the code is yours.
        </P>
        <P>
          Every preview on this site is the real Rust component, compiled to WebAssembly and drawn by GPUI in your
          browser. One <Code>Theme</Code> struct controls every color and radius. See{" "}
          <A href="/docs/theming">Theming</A>.
        </P>
        <P>
          The first release covers forms and inputs (with IME, selection and clipboard), overlays (Dialog, Sheet,
          Drawer, Popover, menus, Tooltip and Toast), navigation, layout and display components, animated the way their
          shadcn counterparts are. Browse them all under <A href="/docs/components">Components</A>.
        </P>
      </>
    ),
  },
];

/** "December 2026 - Open Source, cargo install and Blocks", as shadcn titles its entries. */
export function entryHeading(entry: ChangelogEntry) {
  const month = new Date(`${entry.date}T00:00:00Z`).toLocaleDateString("en-US", {
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  });
  return `${month} - ${entry.title}`;
}
