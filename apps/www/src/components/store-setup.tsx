import Link from "next/link";

import { CodeBlock } from "@/components/code-block";
import { Code, H2, H3, P, Step, Steps } from "@/components/docs-page";

type File = { path: string; content: string };

const link = "font-medium underline underline-offset-4";

/** The language Shiki highlights a registry file in. */
function lang(path: string) {
  if (path.endsWith(".java")) return "java";
  if (path.endsWith(".swift")) return "swift";
  return "rust";
}

/** Where `cargo hyuskui add` writes a registry file. */
function target(path: string) {
  return `src/${path}`;
}

/** Whether a registry item has setup steps: native code to compile, permissions to declare. */
export function hasSetup(name: string) {
  return name in SETUP;
}

/**
 * Setup for the pieces that need more than the copied Rust: the purchase API, the three store
 * backends, the QR scanners' native camera code, deep links' and push notifications' platform files. The stores have nothing to look at, so their
 * pages show these steps and every file in place of a live preview.
 */
export function StoreSetup({ name, files }: { name: string; files: File[] }) {
  const steps = SETUP[name];
  if (!steps) return null;
  return (
    <>
      {steps}
      <H2>Source</H2>
      {files.map((file) => (
        <CodeBlock key={file.path} code={file.content} title={target(file.path)} lang={lang(file.path)} />
      ))}
    </>
  );
}

/** build.rs for one Swift file: compiles it for iOS targets and links it with `frameworks`. */
function swiftBuildRs(file: string, module: string, lib: string, frameworks: string[]) {
  return `use std::{env, path::{Path, PathBuf}, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        build_swift(Path::new("src/ios/swift/${file}"), "${module}", "${lib}", &[${frameworks.map((f) => `"${f}"`).join(", ")}]);
    }
}

fn build_swift(source: &Path, module: &str, lib: &str, frameworks: &[&str]) {
    println!("cargo:rerun-if-changed={}", source.display());
    let target = env::var("TARGET").unwrap();
    let simulator = target.ends_with("-sim") || target.starts_with("x86_64");
    let sdk = if simulator { "iphonesimulator" } else { "iphoneos" };
    let arch = if target.starts_with("x86_64") { "x86_64" } else { "arm64" };
    let os = env::var("IPHONEOS_DEPLOYMENT_TARGET").unwrap_or_else(|_| "15.0".into());
    let swift_target = format!("{arch}-apple-ios{os}{}", if simulator { "-simulator" } else { "" });
    let run = |cmd: &mut Command| {
        let out = cmd.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let sdk_path = run(Command::new("xcrun").args(["--sdk", sdk, "--show-sdk-path"]));
    let swiftc = run(Command::new("xcrun").args(["--sdk", sdk, "--find", "swiftc"]));
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    run(Command::new(&swiftc)
        .args(["-parse-as-library", "-swift-version", "5", "-O", "-emit-library", "-static"])
        .args(["-module-name", module, "-target", &swift_target, "-sdk", &sdk_path])
        .arg(source)
        .arg("-o")
        .arg(out_dir.join(format!("lib{lib}.a"))));
    let toolchain = Path::new(&swiftc).parent().unwrap().join("../lib/swift").join(sdk);
    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-search=native={}", toolchain.display());
    println!("cargo:rustc-link-search=native={sdk_path}/usr/lib/swift");
    println!("cargo:rustc-link-lib=static={lib}");
    for framework in frameworks {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
    println!("cargo:rustc-link-lib=dylib=swiftCore");
}`;
}

const JAVA_SOURCES = `android {
    sourceSets {
        getByName("main") {
            // The folder cargo hyuskui add wrote, relative to this file.
            java.srcDir("../../src/android/java")
        }
    }
}`;

function SwiftStep({ what }: { what: string }) {
  return (
    <P>
      {what} Build it for iOS targets and link it with the Swift runtime; your app&apos;s deployment target must be iOS 15
      or later. With other Swift files, such as{" "}
      <Link href="/docs/ios/storekit" className={link}>
        StoreKit
      </Link>
      &apos;s, call <Code>build_swift</Code> once for each.
    </P>
  );
}

const UREQ_CLIENT = `use std::io::Read;

use futures::{AsyncReadExt, future::BoxFuture};
use gpui::http_client::{AsyncBody, HttpClient, Request, Response, Url, http::HeaderValue};

pub struct UreqClient;

impl HttpClient for UreqClient {
    fn user_agent(&self) -> Option<&HeaderValue> {
        None
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(&self, request: Request<AsyncBody>) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            tx.send(send_blocking(request)).ok();
        });
        Box::pin(async move { rx.await? })
    }
}

fn send_blocking(request: Request<AsyncBody>) -> anyhow::Result<Response<AsyncBody>> {
    let (parts, mut body) = request.into_parts();
    let mut bytes = Vec::new();
    futures::executor::block_on(body.read_to_end(&mut bytes))?;
    let mut call = ureq::request(parts.method.as_str(), &parts.uri.to_string());
    for (name, value) in &parts.headers {
        call = call.set(name.as_str(), value.to_str()?);
    }
    // ureq reports 4xx and 5xx as errors; hand them back as responses like any other.
    let response = match call.send_bytes(&bytes) {
        Ok(response) | Err(ureq::Error::Status(_, response)) => response,
        Err(error) => return Err(error.into()),
    };
    let status = response.status();
    let mut out = Vec::new();
    response.into_reader().read_to_end(&mut out)?;
    Ok(Response::builder().status(status).body(AsyncBody::from(out))?)
}`;

const SERVER = `import express from "express";
import Stripe from "stripe";

const stripe = new Stripe(process.env.STRIPE_SECRET_KEY!);
const app = express();

// Only these prices are for sale, and only these pages may receive the buyer back.
const PRICES = new Set(["price_yearly", "price_monthly"]);
const APP_ORIGINS = new Set(["https://app.example.com"]);
const safeReturn = (url?: string) => (url && APP_ORIGINS.has(new URL(url).origin) ? url : undefined);

// Stripe signs webhooks over the raw body, so this route reads it before express.json().
// Events can arrive late, twice or out of order, so each one is only a cue: read the current state
// from Stripe and store that.
app.post("/billing/webhook", express.raw({ type: "application/json" }), async (req, res) => {
  const event = stripe.webhooks.constructEvent(req.body, req.header("stripe-signature")!, process.env.STRIPE_WEBHOOK_SECRET!);
  if (await alreadyHandled(event.id)) return res.sendStatus(200);

  if (event.type === "checkout.session.completed" || event.type === "checkout.session.async_payment_succeeded") {
    const session = await stripe.checkout.sessions.retrieve(event.data.object.id);
    // A free trial or a 100% coupon completes with no_payment_required; the app treats it as bought too.
    const subscription = idOf(session.subscription);
    // A subscription may have lapsed by the time this event arrives; grant only while it's good.
    const current = subscription ? await stripe.subscriptions.retrieve(subscription) : null;
    const good = !current || current.status === "active" || current.status === "trialing";
    if (good && (session.payment_status === "paid" || session.payment_status === "no_payment_required")) {
      // grantAccess must do nothing for a payment or subscription already revoked below.
      await grantAccess({
        user: session.client_reference_id!,
        price: session.metadata!.price,
        session: session.id,
        paymentIntent: idOf(session.payment_intent),
        subscription,
      });
    }
  }
  if (event.type === "customer.subscription.updated" || event.type === "customer.subscription.deleted") {
    const sub = await stripe.subscriptions.retrieve(event.data.object.id);
    // Keep access only while the subscription is in good standing. Store this even for a
    // subscription not seen yet, so a checkout event that arrives later respects it.
    await setSubscriptionAccess(sub.id, sub.status === "active" || sub.status === "trialing");
  }
  if (event.type === "charge.refunded") {
    const charge = await stripe.charges.retrieve(event.data.object.id);
    // Partial refunds keep access; a full refund takes back what this payment bought.
    if (charge.refunded) await takeBack(idOf(charge.payment_intent));
  }
  if (event.type === "charge.dispute.created") {
    await takeBack(idOf(event.data.object.payment_intent));
  }
  await markHandled(event.id);
  res.sendStatus(200);
});

const idOf = (value: string | { id: string } | null) => (typeof value === "string" ? value : value?.id ?? null);

// Takes back what a refunded or disputed payment bought: the one-time purchase, or the subscription
// whose invoice it paid. Revocations are permanent, so a late event can't grant them again.
async function takeBack(paymentIntent: string | null) {
  if (!paymentIntent) return; // a charge made outside Checkout, so nothing this app granted
  await revokePayment(paymentIntent);
  const payments = await stripe.invoicePayments.list({
    payment: { type: "payment_intent", payment_intent: paymentIntent },
    expand: ["data.invoice"],
  });
  for (const payment of payments.data) {
    const invoice = payment.invoice as Stripe.Invoice;
    const subscription = idOf(invoice.parent?.subscription_details?.subscription ?? null);
    if (subscription) {
      await stripe.subscriptions.cancel(subscription);
      await revokeSubscription(subscription);
    }
  }
}

app.use(express.json());
app.use("/billing", requireUser); // sets req.user from the Authorization header

app.post("/billing/checkout", async (req, res) => {
  const { price, return_url } = req.body;
  if (!PRICES.has(price)) return res.status(400).json({ error: "unknown price" });
  const back = safeReturn(return_url);
  const recurring = (await stripe.prices.retrieve(price)).recurring;
  const session = await stripe.checkout.sessions.create({
    mode: recurring ? "subscription" : "payment",
    line_items: [{ price, quantity: 1 }],
    customer: req.user.stripeCustomerId,
    client_reference_id: req.user.id,
    metadata: { price },
    // The web app comes back to itself; the desktop app polls, so the buyer sees your page.
    success_url: back ? \`\${back}\${back.includes("?") ? "&" : "?"}stripe_session={CHECKOUT_SESSION_ID}\` : "https://example.com/paid",
    cancel_url: back ?? "https://example.com/cancelled",
  });
  res.json({ id: session.id, url: session.url });
});

app.get("/billing/checkout/:id", async (req, res) => {
  const session = await stripe.checkout.sessions.retrieve(req.params.id);
  if (session.client_reference_id !== req.user.id) return res.sendStatus(404);
  res.json({ status: session.status, payment_status: session.payment_status, price: session.metadata?.price });
});

app.get("/billing/purchases", async (req, res) => {
  res.json({ purchases: await purchasesFor(req.user.id) }); // [{ price, id }] from your database
});

app.post("/billing/portal", async (req, res) => {
  const portal = await stripe.billingPortal.sessions.create({
    customer: req.user.stripeCustomerId,
    return_url: safeReturn(req.body.return_url) ?? "https://example.com/account",
  });
  res.json({ url: portal.url });
});

app.listen(4242);`;

const APNS_SCRIPT = `#!/usr/bin/env bash
# Sends one notification through APNs with token auth. Nothing secret lives in this file:
#   APNS_KEY_FILE  path to the AuthKey_XXXXXXXXXX.p8 you downloaded from your Apple developer account
#   APNS_KEY_ID    that key's 10-character id
#   APNS_TEAM_ID   your 10-character team id
#   APNS_TOPIC     your app's bundle id
#   APNS_HOST      api.sandbox.push.apple.com for development builds, api.push.apple.com for release
# Usage: ./apns.sh <device token> ['<json payload>']
set -euo pipefail
token="$1"
payload="\${2:-}"
[ -n "$payload" ] || payload='{"aps":{"alert":{"title":"Hello","body":"From your server"}}}'

b64url() { openssl base64 -A | tr '+/' '-_' | tr -d '='; }

header=$(printf '{"alg":"ES256","kid":"%s"}' "$APNS_KEY_ID" | b64url)
claims=$(printf '{"iss":"%s","iat":%d}' "$APNS_TEAM_ID" "$(date +%s)" | b64url)
# Testing only: a real server makes one JWT and reuses it for 20 to 60 minutes, since APNs turns
# away tokens made more often than that.
# openssl signs in DER; a JWT wants the two 32-byte numbers r and s side by side.
sig=$(mktemp)
trap 'rm -f "$sig"' EXIT
printf '%s.%s' "$header" "$claims" | openssl dgst -sha256 -sign "$APNS_KEY_FILE" > "$sig"
ints=($(openssl asn1parse -inform DER -in "$sig" | awk -F: '/INTEGER/ {print $NF}'))
pad() { printf '%064s' "$1" | tr ' ' 0 | tail -c 64; }
signature=$(printf '%s%s' "$(pad "\${ints[0]}")" "$(pad "\${ints[1]}")" | xxd -r -p | b64url)
jwt="$header.$claims.$signature"

curl --http2 --fail-with-body -sS \\
  -H "authorization: bearer $jwt" \\
  -H "apns-topic: $APNS_TOPIC" \\
  -H "apns-push-type: alert" \\
  -H "apns-priority: 10" \\
  -d "$payload" \\
  "https://\${APNS_HOST:-api.sandbox.push.apple.com}/3/device/$token"`;

const FCM_SCRIPT = `#!/usr/bin/env bash
# Sends one message through FCM HTTP v1 with a service account. Nothing secret lives in this file:
#   FCM_SERVICE_ACCOUNT  path to the service account JSON key from your Firebase project
#                        (Project settings > Service accounts > Generate new private key)
# Usage: ./fcm.sh <registration token> ['<json data object>']
# Needs openssl, curl and python3 (for reading JSON).
set -euo pipefail
token="$1"
data="\${2:-}"
[ -n "$data" ] || data='{"title":"Hello","body":"From your server"}'

field() { python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))[sys.argv[2]])' "$FCM_SERVICE_ACCOUNT" "$1"; }
b64url() { openssl base64 -A | tr '+/' '-_' | tr -d '='; }

email=$(field client_email)
project=$(field project_id)
key=$(mktemp)
trap 'rm -f "$key"' EXIT
field private_key > "$key"

# A JWT signed with the service account's key, traded for an hour-long OAuth access token.
now=$(date +%s)
header=$(printf '{"alg":"RS256","typ":"JWT"}' | b64url)
claims=$(printf '{"iss":"%s","scope":"https://www.googleapis.com/auth/firebase.messaging","aud":"https://oauth2.googleapis.com/token","iat":%d,"exp":%d}' \\
  "$email" "$now" "$((now + 3600))" | b64url)
signature=$(printf '%s.%s' "$header" "$claims" | openssl dgst -sha256 -sign "$key" | b64url)
access=$(curl -sS --fail-with-body https://oauth2.googleapis.com/token \\
  --data-urlencode grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer \\
  --data-urlencode "assertion=$header.$claims.$signature" |
  python3 -c 'import json,sys; print(json.load(sys.stdin)["access_token"])')

# A data-only message: the app shows it itself, foreground or not.
curl -sS --fail-with-body "https://fcm.googleapis.com/v1/projects/$project/messages:send" \\
  -H "authorization: Bearer $access" \\
  -H "content-type: application/json" \\
  -d "{\\"message\\":{\\"token\\":\\"$token\\",\\"data\\":$data,\\"android\\":{\\"priority\\":\\"high\\"}}}"`;

/** Every haptic in the haptics API and what each platform plays for it: the Android constant on
 * Android 14 and later, then what older versions get instead. */
const HAPTICS: [call: string, use: string, ios: string, android: string, older?: string][] = [
  ["impact(Impact::Light)", "A small piece clicks into place", "Impact .light", "CONTEXT_CLICK"],
  ["impact(Impact::Medium)", "A card snaps to a slot", "Impact .medium", "VIRTUAL_KEY"],
  ["impact(Impact::Heavy)", "Something large lands", "Impact .heavy", "LONG_PRESS"],
  ["impact(Impact::Soft)", "A cushioned, spread-out bump", "Impact .soft", "CLOCK_TICK"],
  ["impact(Impact::Rigid)", "A short, hard knock", "Impact .rigid", "KEYBOARD_RELEASE", "KEYBOARD_TAP before 8.1"],
  ["selection()", "A picker, segment or stepper moved a step", "Selection", "SEGMENT_TICK", "CLOCK_TICK before 14"],
  ["notification(Notification::Success)", "A task finished, such as a payment", "Notification .success", "CONFIRM", "A click vibration before 11"],
  ["notification(Notification::Warning)", "Something needs attention", "Notification .warning", "A heavy click vibration"],
  ["notification(Notification::Error)", "A task failed", "Notification .error", "REJECT", "A double click vibration before 11"],
  ["toggle(true)", "A switch turned on", "Impact .light, as UISwitch", "TOGGLE_ON", "CONTEXT_CLICK before 14"],
  ["toggle(false)", "A switch turned off", "Impact .light, as UISwitch", "TOGGLE_OFF", "CONTEXT_CLICK before 14"],
  ["threshold(true)", "A drag passed the point where letting go acts", "Impact .medium", "GESTURE_THRESHOLD_ACTIVATE", "CONTEXT_CLICK before 14"],
  ["threshold(false)", "The drag backed out of it", "Impact .light", "GESTURE_THRESHOLD_DEACTIVATE", "CLOCK_TICK before 14"],
];

function HapticsTable() {
  return (
    <>
      <H2>Every haptic</H2>
      <P>
        Thirteen in all. Each function plays one, or pass any <Code>Feedback</Code> to <Code>haptics::play</Code>. On iOS
        they play UIKit&apos;s impact, selection and notification feedback generators; on Android, haptic feedback
        constants, and vibrations (which need the <Code>VIBRATE</Code> permission) where none fits.
      </P>
      <div className="overflow-x-auto">
        <table className="w-full text-left text-[14px] leading-6">
          <thead>
            <tr className="border-b">
              <th className="py-2 pr-4 font-medium">Haptic</th>
              <th className="py-2 pr-4 font-medium">iOS</th>
              <th className="py-2 font-medium">Android</th>
            </tr>
          </thead>
          <tbody className="align-top">
            {HAPTICS.map(([call, use, ios, android, older]) => (
              <tr key={call} className="border-b">
                <td className="py-2 pr-4">
                  <Code>{call}</Code>
                  <div className="text-muted-foreground">{use}</div>
                </td>
                <td className="py-2 pr-4">{ios}</td>
                <td className="py-2">
                  {/^[A-Z_]+$/.test(android) ? <Code>{android}</Code> : android}
                  {older && <div className="text-muted-foreground">{older}</div>}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}

const SETUP: Record<string, React.ReactNode> = {
  payments: (
    <>
      <H2>How it fits together</H2>
      <P>
        Screens never talk to a store directly. The{" "}
        <Link href="/docs/ios/paywall" className={link}>iOS paywall</Link>,{" "}
        <Link href="/docs/android/paywall" className={link}>Android paywall</Link> and{" "}
        <Link href="/docs/components/checkout" className={link}>checkout card</Link> drive a <Code>PurchaseFlow</Code>, which
        calls whatever <Code>Store</Code> the app installed at startup. Install one per platform:
      </P>
      <CodeBlock
        code={`// iOS: StoreKit 2
crate::ui::payments::init(crate::ios::storekit::AppStore::new(), cx);

// Android: Google Play Billing
crate::ui::payments::init(crate::android::play_billing::PlayStore::new(), cx);

// Desktop and web: Stripe Checkout, through your server
crate::ui::payments::init(StripeCheckout::new("https://api.example.com/billing").products(plans), cx);

// While building screens: a store that answers however you tell it to
crate::ui::payments::init(DemoStore::new(), cx);`}
      />
      <P>
        If nothing is installed, every purchase fails with &quot;No store is set up in this app&quot;, so a missing line
        never unlocks anything. <Code>payments::owns(id, cx)</Code> answers whether the buyer has a product. At launch{" "}
        <Code>init</Code> asks the store quietly what the buyer already owns, with no sign-in sheet, and an open paywall
        switches to the subscribed state when the answer arrives.
      </P>
      <P>
        The stores: <Link href="/docs/ios/storekit" className={link}>StoreKit</Link>,{" "}
        <Link href="/docs/android/play-billing" className={link}>Play Billing</Link> and{" "}
        <Link href="/docs/components/stripe-checkout" className={link}>Stripe Checkout</Link>.
      </P>
    </>
  ),

  deep_links: (
    <>
      <H2>Two kinds of link</H2>
      <P>
        A <strong>custom scheme</strong> such as <Code>myapp://product/42</Code> needs no website and works the moment the
        app is installed, which makes it right for links between your own apps, QR codes and testing. Nothing stops
        another app from registering the same scheme, though, so treat whatever it carries as public.
      </P>
      <P>
        A <strong>Universal Link</strong> (iOS) or <strong>App Link</strong> (Android) is an ordinary{" "}
        <Code>https://example.com/product/42</Code> address. The system opens your app for it only after your domain
        vouches for the app in a file you host, so no other app can claim it, and the same link opens your website on a
        device without the app. Use these for links people share.
      </P>
      <P>
        Both arrive the same way. For a custom scheme the host counts as the first path segment, so{" "}
        <Code>myapp://product/42</Code> and <Code>https://example.com/product/42</Code> reach the same route.
      </P>

      <H2>Usage</H2>
      <CodeBlock
        code={`enum Screen { Product(u32), Settings }

fn router() -> Router<Screen> {
    Router::new()
        .scheme("myapp")
        .domain("example.com")
        // Check every value: a link can say anything.
        .route("/product/:id", |p| p.get("id")?.parse().ok().map(Screen::Product))
        .route("/settings", |_| Some(Screen::Settings))
}

fn main() {
    let app = gpui_platform::application();
    // iOS and macOS: before run, so the link that launches the app isn't missed.
    crate::ui::deep_links::listen(&app);
    app.run(|cx| {
        // Android: crate::android::deep_links::listen(cx);
        let router = router();
        crate::ui::deep_links::on_open_url(cx, move |url, cx| match router.resolve(url) {
            Ok(screen) => { /* show it */ }
            Err(_) => { /* stay where you are */ }
        })
        .detach();
        // ...open the window
    });
}`}
      />
      <P>
        Every link reaches <Code>on_open_url</Code> exactly once, the one that launched the app included; links that
        arrive before anything subscribes wait for the first subscriber. <Code>initial_url(cx)</Code> tells you which
        link launched the app, for deciding whether to skip an intro, not for navigating again.{" "}
        <Code>open(url, cx)</Code> sends a link through the same path from inside the app: a scanned QR code, a push
        notification or a test.
      </P>

      <H2>Links are untrusted input</H2>
      <P>
        Any web page, app or QR code can open your app with any link, and on Android any app can send one straight to
        the activity whatever its intent filters say. So:
      </P>
      <ul className="ml-6 flex list-disc flex-col gap-2 leading-7 text-foreground/90">
        <li>
          Route through a <Code>Router</Code>. It takes only the schemes and exact domains you list (never{" "}
          <Code>http:</Code>), refuses user names, ports and URLs over 2,048 characters, splits the path before
          decoding each segment once, and turns down bad escapes, an encoded <Code>/</Code> or <Code>\</Code>, control
          characters and <Code>.</Code> or <Code>..</Code> segments. Unknown paths go nowhere.
        </li>
        <li>
          Check each value in the route&apos;s handler: parse ids, look names up in a list you own, and return{" "}
          <Code>None</Code> for anything else.
        </li>
        <li>
          A link only shows a screen. It never buys, sends, deletes or confirms anything; the person does that on the
          screen it opens.
        </li>
        <li>
          Never put a token, password or one-time code in a custom-scheme link, where another app could receive it.
        </li>
        <li>Don&apos;t log whole URLs; they can hold personal details.</li>
      </ul>

      <H2>iOS</H2>
      <P>
        GPUI&apos;s iOS platform already passes the scene&apos;s URL events to <Code>listen</Code>: a scheme link at launch
        or while running, and a Universal Link&apos;s browsing activity. No Swift is needed.
      </P>
      <Steps>
        <Step title="Register the scheme in Info.plist">
          <CodeBlock
            lang="xml"
            title="Info.plist"
            code={`<key>CFBundleURLTypes</key>
<array>
    <dict>
        <key>CFBundleURLName</key>
        <string>com.example.app</string>
        <key>CFBundleURLSchemes</key>
        <array>
            <string>myapp</string>
        </array>
    </dict>
</array>`}
          />
        </Step>
        <Step title="Add the Associated Domains entitlement">
          <P>
            Turn on Associated Domains for the App ID in your Apple Developer account, then sign the app with this
            entitlement and a provisioning profile that includes it. An app signed without a profile (
            <Code>codesign --sign -</Code>) won&apos;t even launch with it, so leave it out of such Simulator builds.
          </P>
          <CodeBlock
            lang="xml"
            title="App.entitlements"
            code={`<key>com.apple.developer.associated-domains</key>
<array>
    <string>applinks:example.com</string>
</array>`}
          />
        </Step>
        <Step title="Host apple-app-site-association">
          <P>
            Serve this at <Code>https://example.com/.well-known/apple-app-site-association</Code>: no file extension,{" "}
            <Code>application/json</Code>, valid HTTPS and no redirects. The app ID is your Team ID, a dot and the bundle
            ID. List only the paths the app handles; the rest keep opening in Safari.
          </P>
          <CodeBlock
            lang="json"
            title=".well-known/apple-app-site-association"
            code={`{
  "applinks": {
    "details": [
      {
        "appIDs": ["ABCDE12345.com.example.app"],
        "components": [
          { "/": "/product/*" },
          { "/": "/settings" }
        ]
      }
    ]
  }
}`}
          />
          <P>
            iOS fetches the file through Apple&apos;s CDN when the app is installed, so a change can take a while to
            reach devices. See what Apple has with{" "}
            <Code>curl https://app-site-association.cdn-apple.com/a/v1/example.com</Code>. While developing, add{" "}
            <Code>?mode=developer</Code> to the entitlement (<Code>applinks:example.com?mode=developer</Code>) and turn
            on Developer Mode to fetch it straight from your server.
          </P>
        </Step>
      </Steps>

      <H2>Android</H2>
      <P>
        Links arrive at a small Java activity that hands them to Rust; its manifest lines, the{" "}
        <Code>assetlinks.json</Code> to host and the verification commands are on the{" "}
        <Link href="/docs/android/deep-links" className={link}>
          Android Deep Links
        </Link>{" "}
        page.
      </P>

      <H2>Test it</H2>
      <H3>iOS Simulator</H3>
      <CodeBlock
        lang="bash"
        code={`# Warm: the app is running
xcrun simctl openurl booted "myapp://product/42"

# Cold: quit it first, then open the link
xcrun simctl terminate booted com.example.app
xcrun simctl openurl booted "myapp://product/42"`}
      />
      <P>
        iOS may ask &quot;Open in …?&quot; first. A Universal Link can only be tested end to end on a device, from an app
        signed with your team and a domain serving the file: tap the link in Notes or Messages, since typing it into
        Safari&apos;s address bar opens the website.
      </P>
      <H3>Android emulator</H3>
      <CodeBlock
        lang="bash"
        code={`# Warm, or cold after: adb shell am force-stop com.example.app
adb shell am start -a android.intent.action.VIEW -d "myapp://product/42" com.example.app

# App Links: ask Android to check your domain again, then read the result
adb shell pm verify-app-links --re-verify com.example.app
adb shell pm get-app-links com.example.app`}
      />
    </>
  ),

  "android/deep_links": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the activity into your Gradle app">
          <P>
            Links arrive at <Code>HyuskuiLinkActivity</Code>, in <Code>src/android/java</Code>. It never shows a window:
            it keeps the link, brings your app forward (starting it if needed) and finishes. Because it holds the intent
            filters, your GPUI activity needs no change, whichever one it is.
          </P>
          <CodeBlock
            lang="kotlin"
            title="app/build.gradle.kts"
            code={`android {
    sourceSets {
        getByName("main") {
            // The folder cargo hyuskui add wrote, relative to this file.
            java.srcDir("../../src/android/java")
        }
    }
}`}
          />
        </Step>
        <Step title="Declare it with your links">
          <P>
            One filter for the custom scheme and a separate one for verified https links, since the{" "}
            <Code>&lt;data&gt;</Code> lines inside one filter combine. <Code>autoVerify</Code> asks Android to check your
            domain when the app is installed. Keep the path prefix to what the app handles.
          </P>
          <CodeBlock
            lang="xml"
            title="AndroidManifest.xml"
            code={`<activity
    android:name="dev.hyuskui.links.HyuskuiLinkActivity"
    android:exported="true"
    android:excludeFromRecents="true"
    android:noHistory="true"
    android:theme="@android:style/Theme.Translucent.NoTitleBar">
    <intent-filter>
        <action android:name="android.intent.action.VIEW" />
        <category android:name="android.intent.category.DEFAULT" />
        <category android:name="android.intent.category.BROWSABLE" />
        <data android:scheme="myapp" />
    </intent-filter>
    <intent-filter android:autoVerify="true">
        <action android:name="android.intent.action.VIEW" />
        <category android:name="android.intent.category.DEFAULT" />
        <category android:name="android.intent.category.BROWSABLE" />
        <data android:scheme="https" />
        <data android:host="example.com" />
        <data android:pathPrefix="/product/" />
    </intent-filter>
</activity>`}
          />
        </Step>
        <Step title="Listen at startup">
          <CodeBlock
            code={`app.run(|cx| {
    crate::android::deep_links::listen(cx);
    crate::ui::deep_links::on_open_url(cx, |url, cx| { /* route it */ }).detach();
});`}
          />
        </Step>
        <Step title="Host assetlinks.json">
          <P>
            Serve this at <Code>https://example.com/.well-known/assetlinks.json</Code> as <Code>application/json</Code>,
            over HTTPS with no redirects. It names your package and the SHA-256 fingerprint of the key that signs the
            installed app.
          </P>
          <CodeBlock
            lang="json"
            title=".well-known/assetlinks.json"
            code={`[
  {
    "relation": ["delegate_permission/common.handle_all_urls"],
    "target": {
      "namespace": "android_app",
      "package_name": "com.example.app",
      "sha256_cert_fingerprints": [
        "14:6D:E9:83:C5:73:06:50:D8:EE:B9:95:2F:34:FC:64:16:A0:83:42:E6:1D:BE:A8:8A:04:96:B2:3F:CF:44:E5"
      ]
    }
  }
]`}
          />
          <P>
            With Play App Signing, Google signs what users install: copy the app signing key&apos;s SHA-256 from Play
            Console, under Test and release, App integrity. For builds you sign yourself, read it from your keystore
            and add it as a second entry:
          </P>
          <CodeBlock lang="bash" code={`keytool -list -v -keystore release.jks -alias upload | grep SHA256`} />
        </Step>
        <Step title="Keep the activity in release builds">
          <P>
            Rust finds the activity by name through JNI, which R8 can&apos;t see. With <Code>isMinifyEnabled</Code> on,
            keep it:
          </P>
          <CodeBlock lang="txt" title="app/proguard-rules.pro" code={`-keep class dev.hyuskui.links.** { *; }`} />
        </Step>
        <Step title="Test it">
          <CodeBlock
            lang="bash"
            code={`# Warm, or cold after: adb shell am force-stop com.example.app
adb shell am start -a android.intent.action.VIEW -d "myapp://product/42" com.example.app

adb shell pm verify-app-links --re-verify com.example.app
adb shell pm get-app-links com.example.app`}
          />
          <P>
            <Code>get-app-links</Code> lists each domain with its state. <Code>verified</Code> means the domain&apos;s
            assetlinks.json named this package and its signing key, so https links open the app directly.{" "}
            <Code>none</Code> means it hasn&apos;t been checked yet, and a number of 1024 or more means the check failed:
            the file is missing, unreachable or names another key. Until then https links open the browser, and{" "}
            <Code>am start</Code> with the package named still reaches the app, which proves delivery but not
            verification. If it says &quot;unable to resolve Intent&quot;, the link&apos;s host or path isn&apos;t in
            any intent filter. To try routing before the file is up, approve the domain for this device by hand:
          </P>
          <CodeBlock
            lang="bash"
            code={`adb shell pm set-app-links-user-selection --user cur --package com.example.app true example.com`}
          />
        </Step>
      </Steps>
      <P>
        Links from Recents or a recreated activity aren&apos;t delivered again, and a link with a line break in it is
        dropped. Route everything through <Link href="/docs/components/deep-links" className={link}>the Router</Link>{" "}
        anyway: an exported activity takes links from any app.
      </P>
    </>
  ),

  "android/play_billing": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Add Play Billing to your Gradle app">
          <P>
            The Billing work is Java, in <Code>src/android/java</Code>. Compile it into the app and add the library. Its
            manifest brings the <Code>BILLING</Code> permission.
          </P>
          <CodeBlock
            lang="kotlin"
            title="app/build.gradle.kts"
            code={`android {
    sourceSets {
        getByName("main") {
            // The folder cargo hyuskui add wrote, relative to this file.
            java.srcDir("../../src/android/java")
        }
    }
}

dependencies {
    implementation("com.android.billingclient:billing:9.2.1")
}`}
          />
        </Step>
        <Step title="Keep the helper in release builds">
          <P>
            Rust finds the helper by name through JNI, which R8 can&apos;t see. With <Code>isMinifyEnabled</Code> on, keep
            it:
          </P>
          <CodeBlock
            lang="txt"
            title="app/proguard-rules.pro"
            code={`-keep class dev.hyuskui.billing.HyuskuiPlayBilling { public static *; }`}
          />
        </Step>
        <Step title="Install the store">
          <CodeBlock code={`crate::ui::payments::init(crate::android::play_billing::PlayStore::new(), cx);`} />
          <P>
            Product IDs are your subscription and one-time product IDs from the Play Console. Each subscription sells its
            base plan, at the price Play formats for the buyer. Purchases are never consumed, so sell subscriptions and
            one-time unlocks; consumables such as coin packs aren&apos;t supported.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            Play answers only for an app it knows: upload a build to an internal testing track, add your Google account as
            a license tester, and run on a device or emulator signed in to the Play Store with that account. Anywhere
            else Billing reports itself unavailable and the paywall says to sign in to the Play Store.
          </P>
        </Step>
      </Steps>
      <P>
        Purchases are acknowledged on the device, so Play doesn&apos;t refund them after three days. If a server grants
        access, have it verify the purchase token with the Google Play Developer API first.
      </P>
    </>
  ),

  "ios/storekit": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the Swift file in build.rs">
          <P>
            StoreKit 2 has no C or Objective-C interface, so a small Swift file does the StoreKit work. Build it for iOS
            targets and link it with the Swift runtime. Your app&apos;s deployment target must be iOS 15 or later.
          </P>
          <CodeBlock
            title="build.rs"
            code={`use std::{env, path::{Path, PathBuf}, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        build_storekit(Path::new("src/ios/swift/HyuskuiStoreKit.swift"));
    }
}

fn build_storekit(source: &Path) {
    println!("cargo:rerun-if-changed={}", source.display());
    let target = env::var("TARGET").unwrap();
    let simulator = target.ends_with("-sim") || target.starts_with("x86_64");
    let sdk = if simulator { "iphonesimulator" } else { "iphoneos" };
    let arch = if target.starts_with("x86_64") { "x86_64" } else { "arm64" };
    let os = env::var("IPHONEOS_DEPLOYMENT_TARGET").unwrap_or_else(|_| "15.0".into());
    let swift_target = format!("{arch}-apple-ios{os}{}", if simulator { "-simulator" } else { "" });
    let run = |cmd: &mut Command| {
        let out = cmd.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let sdk_path = run(Command::new("xcrun").args(["--sdk", sdk, "--show-sdk-path"]));
    let swiftc = run(Command::new("xcrun").args(["--sdk", sdk, "--find", "swiftc"]));
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    run(Command::new(&swiftc)
        .args(["-parse-as-library", "-swift-version", "5", "-O", "-emit-library", "-static"])
        .args(["-module-name", "HyuskuiStoreKit", "-target", &swift_target, "-sdk", &sdk_path])
        .arg(source)
        .arg("-o")
        .arg(out_dir.join("libhyuskui_storekit.a")));
    let toolchain = Path::new(&swiftc).parent().unwrap().join("../lib/swift").join(sdk);
    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-search=native={}", toolchain.display());
    println!("cargo:rustc-link-search=native={sdk_path}/usr/lib/swift");
    println!("cargo:rustc-link-lib=static=hyuskui_storekit");
    println!("cargo:rustc-link-lib=framework=StoreKit");
    println!("cargo:rustc-link-lib=dylib=swiftCore");
}`}
          />
        </Step>
        <Step title="Install the store">
          <CodeBlock code={`crate::ui::payments::init(crate::ios::storekit::AppStore::new(), cx);`} />
          <P>
            Product IDs are the ones you set up in App Store Connect. Sell subscriptions and non-consumables; consumables
            aren&apos;t supported. At launch the store reads what this device already knows; Restore Purchases calls{" "}
            <Code>AppStore.sync()</Code>, which Apple asks apps to do only when the buyer taps it.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            The App Store answers once your app has In-App Purchase products in App Store Connect and a signed build runs on
            a device signed in to a Sandbox account. Until then StoreKit finds no products and the paywall says so.
          </P>
        </Step>
      </Steps>
      <P>
        StoreKit checks Apple&apos;s signature on each transaction before the paywall unlocks anything, and finishes it.
        Renewals and Ask to Buy approvals that arrive later are finished too, and the app sees them in the next launch
        check. If a server grants access, have it check the transaction with the App Store Server API.
      </P>
    </>
  ),

  stripe_checkout: (
    <>
      <H2>Set up</H2>
      <P>
        The app holds no Stripe key. It asks your server to create a Checkout Session, sends the buyer to Stripe&apos;s
        page, and asks your server whether the session is paid. On desktop Checkout opens in the browser and the card
        waits; on the web this tab goes to Checkout and comes back with <Code>?stripe_session=</Code>, and the paywall opens
        on the paid state.
      </P>
      <Steps>
        <Step title="Give GPUI an HTTP client">
          <P>
            Requests go through <Code>cx.http_client()</Code>. On the web, install{" "}
            <Code>gpui_platform_web::FetchHttpClient</Code> with <Code>Application::with_http_client</Code>. On desktop,
            GPUI has none by default; this one runs each request on its own thread with <Code>ureq</Code> (add{" "}
            <Code>ureq = &quot;2&quot;</Code>, <Code>futures</Code> and <Code>anyhow</Code>):
          </P>
          <CodeBlock title="src/http.rs" code={UREQ_CLIENT} />
          <CodeBlock code={`gpui_platform::application().with_http_client(std::sync::Arc::new(http::UreqClient)).run(|cx| { /* ... */ });`} />
        </Step>
        <Step title="Install the store">
          <CodeBlock
            code={`use crate::ui::payments::{Period, Product};
use crate::ui::stripe_checkout::StripeCheckout;

let store = StripeCheckout::new("https://api.example.com/billing")
    // Who is buying, so your server can tie the purchase to an account.
    .header("Authorization", format!("Bearer {token}"))
    // Product IDs are Stripe price IDs.
    .products(vec![
        Product::new("price_yearly", "Inbox Pro", 29_990_000, "USD").period(Period::Year),
        Product::new("price_monthly", "Inbox Pro", 4_990_000, "USD").period(Period::Month),
    ]);
crate::ui::payments::init(store, cx);`}
          />
        </Step>
        <Step title="Run the server">
          <P>
            Four routes, here with Express and the Stripe Node library. Access comes from the webhook, not from the buyer
            landing on the success page.
          </P>
          <CodeBlock lang="ts" title="server.ts" code={SERVER} />
        </Step>
      </Steps>
    </>
  ),

  push: (
    <>
      <H2>How it fits together</H2>
      <P>
        Your server sends straight to Apple Push Notification service (APNs) and Firebase Cloud Messaging (FCM), with no
        push service in between and nothing to pay for. The app asks permission, gets the device&apos;s token and gives
        it to your server; your server signs each request with a key only it holds. Install a backend per platform at
        startup:
      </P>
      <CodeBlock
        code={`fn main() {
    let app = gpui_platform::application();
    // iOS: before run, so the tap that launched the app isn't missed.
    crate::ios::push::listen(&app);
    app.run(|cx| {
        crate::ui::push::init(crate::ios::push::ApplePush::new(), cx);
        // Android: crate::ui::push::init(crate::android::push::AndroidPush::new(), cx);
        // Previews: crate::ui::push::init(crate::ui::push::DemoPush::new(), cx);

        // A tapped notification whose data has a url opens it through deep links.
        crate::ui::push::open_links(cx).detach();
        // ...open the window
    });
}`}
      />
      <P>
        Without a backend everything says &quot;No push backend is set up in this app&quot;. Deep links must be set up
        too (see <Link href="/docs/components/deep-links" className={link}>Deep Links</Link>): <Code>open_links</Code> hands
        the url to <Code>deep_links::open</Code>, so a notification can only open a screen your router allows.
      </P>

      <H2>Usage</H2>
      <CodeBlock
        code={`use crate::ui::push::{self, Local, When};

// Ask when the person does something notifications help with, after saying why.
let answer = push::request_permission(cx); // Granted, Provisional (iOS) or Denied

// The token for your server. It can change: send it again on every on_token.
let registered = push::register(cx);
push::on_token(cx, |token, cx| { /* POST token.service and token.value to your server */ }).detach();

// Arrived while the app is open. It still shows as a banner.
push::on_notification(cx, |n, cx| { /* n.title, n.body, n.get("thread") */ }).detach();

// Tapped, including the tap that launched the app; taps wait for the first subscriber.
push::on_tap(cx, |n, cx| { /* show what it's about */ }).detach();
let launched_by = push::initial_notification(cx);

// Local notifications need no server.
let id = push::schedule(Local::new("Time to stretch", "", When::After(Duration::from_secs(3600))), cx);
push::cancel(&id_you_kept, cx);`}
      />

      <H2>Sending from your server</H2>
      <P>
        Both services take an HTTPS request per notification. Keep the keys on the server, in its environment or secret
        store; never ship them in the app or commit them. These scripts read everything from the environment, so they
        are safe to keep in a repository.
      </P>
      <H3>APNs: HTTP/2 with a token-auth key</H3>
      <P>
        In your Apple developer account, under Keys, create a key with Apple Push Notifications service enabled and
        download its <Code>.p8</Code> file (you can download it only once). Each request carries a JWT signed with
        it using ES256. Make one and reuse it for 20 to 60 minutes: APNs turns away tokens made more often than that,
        and expires them after an hour. The script makes one per run, which is fine for testing. Development builds get tokens for{" "}
        <Code>api.sandbox.push.apple.com</Code>; TestFlight and App Store builds for <Code>api.push.apple.com</Code>.
      </P>
      <CodeBlock lang="bash" title="apns.sh" code={APNS_SCRIPT} />
      <CodeBlock
        lang="json"
        title="Payload"
        code={`{
  "aps": { "alert": { "title": "Your order shipped", "body": "Tap to see where it is." }, "sound": "default" },
  "url": "myapp://orders/42"
}`}
      />
      <P>
        Keys beside <Code>aps</Code> become the notification&apos;s <Code>data</Code>. APNs answers 200 with an empty body
        on success; a 410 means the token is no longer valid, so delete it.
      </P>
      <H3>FCM: HTTP v1 with a service account</H3>
      <P>
        In the Firebase console, under Project settings, Service accounts, generate a private key. Its JSON file holds the
        key your server signs an OAuth request with; the access token it gets back lasts an hour.
      </P>
      <CodeBlock lang="bash" title="fcm.sh" code={FCM_SCRIPT} />
      <P>
        Send <strong>data-only</strong> messages with <Code>title</Code>, <Code>body</Code> and your own keys, all strings.
        The app shows them itself, in the foreground or not, so their taps reach <Code>on_tap</Code>. One exception:
        when an app has several notifications showing, Android bundles them, and tapping the bundle&apos;s summary
        opens the app without saying which one; tapping a notification inside the expanded bundle works. A message with a{" "}
        <Code>notification</Code> block is shown by Android itself while the app is in the background, and its tap
        reaches the app only if you also set <Code>click_action</Code> to <Code>dev.hyuskui.push.OPEN</Code>. An
        UNREGISTERED error means the token is gone.
      </P>

      <H2>Notifications are untrusted input</H2>
      <P>
        Anyone holding your key can send any payload. Treat the data like a link: <Code>open_links</Code> routes the url
        through your <Code>Router</Code>, and a tap only shows a screen. On Android, keep{" "}
        <Code>HyuskuiPushActivity</Code> unexported, as above: your notifications and FCM&apos;s{" "}
        <Code>click_action</Code> start it from inside the app, and no other app can. A tap on a notification Android
        showed without <Code>click_action</Code> arrives through the launcher activity, which any app can open with the
        same extras, so it comes with <Code>unverified</Code> set; check it before acting on more than a screen. Don&apos;t put secrets, one-time codes or personal details you wouldn&apos;t show on a lock screen in a
        notification.
      </P>
    </>
  ),

  "ios/push": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the Swift file in build.rs">
          <P>
            UNUserNotificationCenter and the app delegate&apos;s token callbacks live in a small Swift file. Build it with
            the <Code>build_swift</Code> function from the{" "}
            <Link href="/docs/ios/qr-scanner" className={link}>QR Scanner</Link> setup:
          </P>
          <CodeBlock
            title="build.rs"
            code={`build_swift(Path::new("src/ios/swift/HyuskuiPush.swift"), "HyuskuiPush", "hyuskui_push", &["UserNotifications"]);`}
          />
        </Step>
        <Step title="Listen before run">
          <P>
            <Code>listen</Code> sets the notification delegate as the app finishes launching, which iOS needs to hand
            over the tap that launched it. GPUI&apos;s app delegate has no token callbacks, so <Code>register</Code> adds
            them to it.
          </P>
        </Step>
        <Step title="Turn on Push Notifications for the App ID">
          <P>
            Remote push needs the <Code>aps-environment</Code> entitlement, and iOS accepts it only from a provisioning
            profile that includes it. In your Apple developer account, enable Push Notifications on the App ID, make a
            new development (and later distribution) profile, and sign with this entitlement. Local notifications need
            none of this.
          </P>
          <CodeBlock
            lang="xml"
            title="app.entitlements"
            code={`<key>aps-environment</key>
<string>development</string>`}
          />
          <P>
            Use <Code>production</Code> in the App Store build. Without the entitlement <Code>register</Code> fails with
            &quot;no valid aps-environment entitlement string found&quot;, and an ad-hoc signed app that claims it
            won&apos;t launch at all.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            Local notifications and simulated pushes work on the Simulator. Drag an <Code>.apns</Code> file onto it, or:
          </P>
          <CodeBlock
            lang="bash"
            code={`cat > link.apns <<'JSON'
{ "aps": { "alert": { "title": "Your order shipped", "body": "Tap to see where it is." } },
  "url": "myapp://orders/42" }
JSON
xcrun simctl push booted com.example.app link.apns`}
          />
          <P>
            A real token and real delivery through APNs need an iPhone, the profile above and your key.
          </P>
        </Step>
      </Steps>
    </>
  ),

  "android/push": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the Java files and add Firebase Messaging">
          <P>
            <Code>HyuskuiPush</Code>, <Code>HyuskuiPushActivity</Code> and <Code>HyuskuiPushReceiver</Code> handle the
            permission, the channel, local notifications and taps. <Code>HyuskuiFirebase</Code> is the only file that
            needs Firebase; leave it and the dependency out if you only want local notifications.
          </P>
          <CodeBlock
            lang="kotlin"
            title="app/build.gradle.kts"
            code={`android {
    sourceSets {
        getByName("main") { java.srcDir("../../src/android/java") }
    }
    buildFeatures { resValues = true }
}

dependencies {
    implementation("com.google.firebase:firebase-messaging:26.0.3")
}`}
          />
        </Step>
        <Step title="Add your Firebase config, without committing it">
          <P>
            Download <Code>google-services.json</Code> from your Firebase project. Firebase only needs four values from
            it, so rather than the google-services Gradle plugin, read them into string resources. Without the file the
            app still builds, FCM stays off, and <Code>register</Code> says why. Keep the file out of git: it isn&apos;t a
            server key, but it names your project.
          </P>
          <CodeBlock
            lang="kotlin"
            title="app/build.gradle.kts"
            code={`val googleServices: Map<String, String> = run {
    val json = file(providers.gradleProperty("googleServicesJson").orNull ?: "google-services.json")
    if (!json.exists()) return@run emptyMap()
    @Suppress("UNCHECKED_CAST")
    val root = groovy.json.JsonSlurper().parse(json) as Map<String, Any?>
    val project = root["project_info"] as Map<String, Any?>
    val clients = root["client"] as List<Map<String, Any?>>
    // The file can list several apps: take the one for this package.
    val client = clients.first {
        ((it["client_info"] as Map<String, Any?>)["android_client_info"] as Map<String, Any?>)["package_name"] ==
            "com.example.app"
    }
    mapOf(
        "google_app_id" to (client["client_info"] as Map<String, Any?>)["mobilesdk_app_id"].toString(),
        "google_api_key" to (client["api_key"] as List<Map<String, Any?>>).first()["current_key"].toString(),
        "gcm_defaultSenderId" to project["project_number"].toString(),
        "project_id" to project["project_id"].toString(),
    )
}

android {
    defaultConfig {
        googleServices.forEach { (name, value) -> resValue("string", name, value) }
    }
}`}
          />
          <CodeBlock lang="bash" title=".gitignore" code={`app/google-services.json`} />
        </Step>
        <Step title="Declare them in the manifest">
          <CodeBlock
            lang="xml"
            title="AndroidManifest.xml"
            code={`<uses-permission android:name="android.permission.POST_NOTIFICATIONS" />
<uses-permission android:name="android.permission.RECEIVE_BOOT_COMPLETED" />

<application>
    <activity
        android:name="dev.hyuskui.push.HyuskuiPushActivity"
        android:exported="false"
        android:excludeFromRecents="true"
        android:noHistory="true"
        android:taskAffinity=""
        android:theme="@android:style/Theme.Translucent.NoTitleBar">
        <intent-filter>
            <action android:name="dev.hyuskui.push.OPEN" />
            <category android:name="android.intent.category.DEFAULT" />
        </intent-filter>
    </activity>
    <receiver android:name="dev.hyuskui.push.HyuskuiPushReceiver" android:exported="false">
        <intent-filter>
            <action android:name="android.intent.action.BOOT_COMPLETED" />
            <action android:name="android.intent.action.MY_PACKAGE_REPLACED" />
        </intent-filter>
    </receiver>
    <service android:name="dev.hyuskui.push.HyuskuiFirebase$MessagingService" android:exported="false">
        <intent-filter>
            <action android:name="com.google.firebase.MESSAGING_EVENT" />
        </intent-filter>
    </service>
    <meta-data
        android:name="com.google.firebase.messaging.default_notification_channel_id"
        android:value="hyuskui.push" />
</application>`}
          />
          <P>
            Add a white-on-transparent <Code>res/drawable/hyuskui_notification</Code> for the status bar icon; without one
            Android&apos;s info icon stands in. If you shrink with R8, keep <Code>dev.hyuskui.push.**</Code>: Rust calls it
            through JNI and <Code>register</Code> finds <Code>HyuskuiFirebase</Code> by name.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            Local notifications work on any emulator. FCM needs one with Google Play, plus your config; send with the
            script on the <Link href="/docs/components/push" className={link}>Push Notifications</Link> page. Scheduled
            notifications are inexact, so Android may hold one for a few minutes in Doze.
          </P>
          <CodeBlock
            lang="bash"
            code={`adb shell dumpsys notification | grep -A3 hyuskui.push   # the channel and what's showing
adb shell cmd notification post -t "Title" tag "Body"      # check the shade works at all`}
          />
        </Step>
      </Steps>
    </>
  ),

  "ios/qr_scanner": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the Swift file in build.rs">
          <P>
            AVFoundation reads the codes in a small Swift file. Build it for iOS targets and link it with the camera
            frameworks and the Swift runtime. Your app&apos;s deployment target must be iOS 15 or later. If you also use{" "}
            <Link href="/docs/ios/storekit" className={link}>
              StoreKit
            </Link>
            , call the same function for each Swift file.
          </P>
          <CodeBlock
            title="build.rs"
            code={`use std::{env, path::{Path, PathBuf}, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        build_swift(
            Path::new("src/ios/swift/HyuskuiQrScanner.swift"),
            "HyuskuiQrScanner",
            "hyuskui_qr_scanner",
            &["AVFoundation", "CoreMedia", "CoreVideo"],
        );
    }
}

fn build_swift(source: &Path, module: &str, lib: &str, frameworks: &[&str]) {
    println!("cargo:rerun-if-changed={}", source.display());
    let target = env::var("TARGET").unwrap();
    let simulator = target.ends_with("-sim") || target.starts_with("x86_64");
    let sdk = if simulator { "iphonesimulator" } else { "iphoneos" };
    let arch = if target.starts_with("x86_64") { "x86_64" } else { "arm64" };
    let os = env::var("IPHONEOS_DEPLOYMENT_TARGET").unwrap_or_else(|_| "15.0".into());
    let swift_target = format!("{arch}-apple-ios{os}{}", if simulator { "-simulator" } else { "" });
    let run = |cmd: &mut Command| {
        let out = cmd.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let sdk_path = run(Command::new("xcrun").args(["--sdk", sdk, "--show-sdk-path"]));
    let swiftc = run(Command::new("xcrun").args(["--sdk", sdk, "--find", "swiftc"]));
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    run(Command::new(&swiftc)
        .args(["-parse-as-library", "-swift-version", "5", "-O", "-emit-library", "-static"])
        .args(["-module-name", module, "-target", &swift_target, "-sdk", &sdk_path])
        .arg(source)
        .arg("-o")
        .arg(out_dir.join(format!("lib{lib}.a"))));
    let toolchain = Path::new(&swiftc).parent().unwrap().join("../lib/swift").join(sdk);
    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-search=native={}", toolchain.display());
    println!("cargo:rustc-link-search=native={sdk_path}/usr/lib/swift");
    println!("cargo:rustc-link-lib=static={lib}");
    for framework in frameworks {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
    println!("cargo:rustc-link-lib=dylib=swiftCore");
}`}
          />
        </Step>
        <Step title="Say why in Info.plist">
          <P>
            iOS shows this line in its camera prompt, and ends any app that asks for the camera without one. Without it the
            scanner says there&apos;s no camera instead of asking.
          </P>
          <CodeBlock
            lang="xml"
            title="Info.plist"
            code={`<key>NSCameraUsageDescription</key>
<string>The camera is used only to read QR codes. Nothing is recorded or saved.</string>`}
          />
        </Step>
        <Step title="Light status bar over the camera">
          <P>
            The camera is dark in both themes. If your app draws dark status bar text, switch it to light while the
            scanner is open, for example with <Code>gpui_platform_ios::ios::set_status_bar_style</Code>.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            Run on an iPhone or iPad: the Simulator has no camera, so after the prompt it says there&apos;s no camera to
            scan with. <Code>.demo(true)</Code> scans a drawn sample code anywhere, as the preview above does.
          </P>
        </Step>
      </Steps>
      <P>
        Frames stay in memory until the next one replaces them; nothing is written to disk or sent anywhere. Use Address
        hands your app the checksummed address, so check it against what the payer expects before sending funds.
      </P>
    </>
  ),

  "android/qr_scanner": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Add the helper and ZXing to your Gradle app">
          <P>
            Camera2 and the decoder run in Java, in <Code>src/android/java</Code>. Compile it into the app and add ZXing,
            which reads QR codes without Google Play services.
          </P>
          <CodeBlock
            lang="kotlin"
            title="app/build.gradle.kts"
            code={`android {
    sourceSets {
        getByName("main") {
            // The folder cargo hyuskui add wrote, relative to this file.
            java.srcDir("../../src/android/java")
        }
    }
}

dependencies {
    implementation("com.google.zxing:core:3.5.3")
}`}
          />
        </Step>
        <Step title="Declare the camera">
          <P>
            The permission lets the app ask; marking the camera optional keeps the app installable on devices without one,
            where the scanner says so.
          </P>
          <CodeBlock
            lang="xml"
            title="AndroidManifest.xml"
            code={`<uses-permission android:name="android.permission.CAMERA" />
<uses-feature android:name="android.hardware.camera.any" android:required="false" />`}
          />
        </Step>
        <Step title="Keep the helper in release builds">
          <P>
            Rust finds the helper by name through JNI, and Android recreates its permission fragment by name, neither of
            which R8 can see. With <Code>isMinifyEnabled</Code> on, keep them:
          </P>
          <CodeBlock lang="txt" title="app/proguard-rules.pro" code={`-keep class dev.hyuskui.qr.** { *; }`} />
        </Step>
        <Step title="Test it">
          <P>
            On the emulator, the back camera shows a virtual room. Put a QR code on its wall with{" "}
            <Code>adb emu virtualscene-image wall code.png</Code>, then walk to it with the emulator&apos;s camera controls.{" "}
            <Code>.demo(true)</Code> scans a drawn sample code instead, as the preview above does.
          </P>
        </Step>
      </Steps>
      <P>
        Frames stay in memory until the next one replaces them; nothing is written to disk or sent anywhere. Use address
        hands your app the checksummed address, so check it against what the payer expects before sending funds.
      </P>
    </>
  ),

  secure_storage: (
    <>
      <H2>How it fits together</H2>
      <P>
        Screens never talk to the Keychain or the Keystore directly. They call <Code>secure_storage</Code>, which hands
        each request to whatever <Code>Vault</Code> the app installed at startup. Install one per platform:
      </P>
      <CodeBlock
        code={`// iOS: the Keychain, with Face ID and Touch ID from LocalAuthentication
crate::ui::secure_storage::init(crate::ios::keychain::Keychain::new(), cx);

// Android: the Android Keystore, with BiometricPrompt
crate::ui::secure_storage::init(crate::android::keystore::Keystore::new().title("Unlock Wallet"), cx);

// Previews and desktop builds: values in memory only, prompts that answer as you tell them
crate::ui::secure_storage::init(DemoVault::new(), cx);`}
      />
      <P>
        If nothing is installed, every call fails with &quot;No secure storage is set up in this app&quot;: a missing line
        never writes a secret somewhere unsafe.
      </P>
      <CodeBlock
        code={`use crate::ui::secure_storage::{self, Accessible, Options, Protection};

// Readable whenever the app runs, only while the device is unlocked, never synced.
secure_storage::set_string("session.token", token, Protection::None, cx).detach();

// Only after Face ID, Touch ID or a fingerprint enrolled right now.
secure_storage::set("wallet.seed", seed_bytes, Protection::Biometrics, cx).detach();

// Readable by background work (a push, a background fetch) after the first unlock.
secure_storage::set_string("sync.cursor", cursor, Options { protection: Protection::None, accessible: Accessible::AfterFirstUnlock }, cx).detach();

// Shows the system prompt for a protected item; Ok(None) when nothing is stored.
let seed = secure_storage::get("wallet.seed", "Unlock your wallet", cx);
let saved = secure_storage::contains("wallet.seed", cx); // never prompts
secure_storage::delete("wallet.seed", cx).detach();`}
      />

      <H2>Biometrics</H2>
      <P>
        <Code>secure_storage::availability(cx)</Code> says what the device can do right now, without a prompt:{" "}
        <Code>Ready</Code>, <Code>NotEnrolled</Code> or <Code>LockedOut</Code> with the kind of sensor (Face ID, Touch ID,
        Optic ID, fingerprint, face, iris), <Code>PasscodeOnly</Code>, or <Code>None</Code>. iOS reports a lockout ahead of
        time; Android only says so when a prompt is shown.
      </P>
      <P>
        <Code>secure_storage::authenticate(reason, Policy::Biometrics, cx)</Code> shows the prompt and returns{" "}
        <Code>Ok(())</Code> or one of <Code>Cancelled</Code>, <Code>Failed</Code> (not recognized), <Code>LockedOut</Code>,{" "}
        <Code>NotEnrolled</Code> or <Code>PasscodeNotSet</Code>. <Code>Policy::BiometricsOrPasscode</Code> lets the
        passcode, PIN or pattern stand in.
      </P>

      <H2>Bound to the key, not to a prompt</H2>
      <P>
        <Code>authenticate</Code> proves only that someone is at the device now. If an app shows the prompt and then reads
        a secret from ordinary storage, anything that can skip the prompt (a hooked or jailbroken app, a debugger, a backup
        of the files) gets the secret without a face or a finger. So a protected item is guarded by the key itself:
      </P>
      <ul className="ml-6 list-disc space-y-2 text-[15px] leading-7">
        <li>
          On iOS the Keychain item carries a <Code>SecAccessControl</Code>. The Keychain and the Secure Enclave refuse to
          return it until the match has happened on the same <Code>LAContext</Code>.
        </li>
        <li>
          On Android the item&apos;s value is encrypted with a key that is wrapped by a Keystore key pair needing
          authentication for every use. The Keystore (the TEE or StrongBox) unwraps it only inside the{" "}
          <Code>BiometricPrompt</Code> that saw the match, through a <Code>CryptoObject</Code>.
        </li>
      </ul>
      <P>
        Reading a protected item is what shows the prompt. Storing one never does, on either platform.
      </P>

      <H2>What protects what</H2>
      <div className="overflow-x-auto">
        <table className="w-full text-left text-[14px] leading-6">
          <thead>
            <tr className="border-b">
              <th className="py-2 pr-4 font-medium"></th>
              <th className="py-2 pr-4 font-medium">iOS</th>
              <th className="py-2 font-medium">Android</th>
            </tr>
          </thead>
          <tbody className="align-top">
            <tr className="border-b">
              <td className="py-2 pr-4 font-medium">Where keys live</td>
              <td className="py-2 pr-4">
                The Keychain, encrypted with keys from the Secure Enclave. Biometric matching happens in the Secure Enclave.
              </td>
              <td className="py-2">
                The Android Keystore: StrongBox (a separate secure chip) when the phone has one, otherwise the TEE,
                which phones have shipped with for years; only a phone with neither keeps keys in software. Values are
                AES-256-GCM files in the app&apos;s no-backup folder.
              </td>
            </tr>
            <tr className="border-b">
              <td className="py-2 pr-4 font-medium">
                <Code>Protection::None</Code>
              </td>
              <td className="py-2 pr-4">
                <Code>kSecAttrAccessibleWhenUnlockedThisDeviceOnly</Code>, or <Code>AfterFirstUnlockThisDeviceOnly</Code>{" "}
                with <Code>Accessible::AfterFirstUnlock</Code>.
              </td>
              <td className="py-2">
                A Keystore AES key. <Code>WhenUnlocked</Code> adds <Code>setUnlockedDeviceRequired</Code> on Android 9 and
                later; before that, and with <Code>AfterFirstUnlock</Code>, it is readable whenever the app runs.
              </td>
            </tr>
            <tr className="border-b">
              <td className="py-2 pr-4 font-medium">
                <Code>Protection::Biometrics</Code>
              </td>
              <td className="py-2 pr-4">
                <Code>.biometryCurrentSet</Code>: only the faces or fingers enrolled when it was stored. No passcode
                fallback. Protected items are <Code>WhenPasscodeSetThisDeviceOnly</Code>, whatever{" "}
                <Code>Accessible</Code> says.
              </td>
              <td className="py-2">
                <Code>setUserAuthenticationRequired</Code> with <Code>AUTH_BIOMETRIC_STRONG</Code> for every use, and{" "}
                <Code>setInvalidatedByBiometricEnrollment(true)</Code>. Class 3 (strong) sensors only.
              </td>
            </tr>
            <tr className="border-b">
              <td className="py-2 pr-4 font-medium">
                <Code>Protection::BiometricsOrPasscode</Code>
              </td>
              <td className="py-2 pr-4">
                <Code>.userPresence</Code>: Face ID, Touch ID or the passcode. Survives enrollment changes.
              </td>
              <td className="py-2">
                <Code>AUTH_BIOMETRIC_STRONG | AUTH_DEVICE_CREDENTIAL</Code>, Android 11 and later; earlier versions answer{" "}
                <Code>NotAvailable</Code>.
              </td>
            </tr>
            <tr className="border-b">
              <td className="py-2 pr-4 font-medium">What invalidates it</td>
              <td className="py-2 pr-4">
                <Code>Biometrics</Code>: adding or removing a face or finger. Any protected item: turning off the passcode,
                which deletes it. The next read returns <Code>Invalidated</Code>.
              </td>
              <td className="py-2">
                <Code>Biometrics</Code>: enrolling a new fingerprint or face, or removing all of them. Any protected item:
                removing the screen lock. The next read returns <Code>Invalidated</Code> and deletes the item.
              </td>
            </tr>
            <tr className="border-b">
              <td className="py-2 pr-4 font-medium">Reinstalling the app</td>
              <td className="py-2 pr-4">
                Keychain items <strong>survive deleting the app</strong> and come back if it is installed again.
              </td>
              <td className="py-2">Uninstalling deletes the keys and the files.</td>
            </tr>
            <tr>
              <td className="py-2 pr-4 font-medium">Backups and new phones</td>
              <td className="py-2 pr-4">
                &quot;This device only&quot;: never in iCloud Keychain, and never restored to another device, even from an
                encrypted backup.
              </td>
              <td className="py-2">
                Keys never leave the phone, and the files sit in <Code>getNoBackupFilesDir()</Code>, so Auto Backup and
                device transfer skip them. An item without its key reads as <Code>Invalidated</Code>.
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <P>
        Because iOS keeps Keychain items after the app is deleted, a reinstalled app can find a signed-in user&apos;s token
        from before. If that&apos;s wrong for your app, clear your keys on first launch:
      </P>
      <CodeBlock
        code={`// A flag in ordinary app storage (deleted with the app) says whether this install has run before.
if !first_run_flag_exists() {
    for key in ["session.token", "wallet.seed"] {
        crate::ui::secure_storage::delete(key, cx).detach();
    }
    write_first_run_flag();
}`}
      />
      <P>
        Values pass through memory as plain bytes while they are read and written. The bridges zero the buffers they
        own once they are done, but the Keychain&apos;s and the JVM&apos;s own copies are freed by the system, and
        anything the app keeps is up to the app. Errors are logged; values never are.
      </P>
    </>
  ),

  "ios/keychain": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the Swift file in build.rs">
          <P>
            Keychain Services and LocalAuthentication are reached through a small Swift file. Build it for iOS targets with
            the same <Code>build_swift</Code> function the{" "}
            <Link href="/docs/ios/qr-scanner" className={link}>
              QR scanner
            </Link>{" "}
            uses, linking Security and LocalAuthentication:
          </P>
          <CodeBlock
            title="build.rs"
            code={`if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
    build_swift(
        Path::new("src/ios/swift/HyuskuiKeychain.swift"),
        "HyuskuiKeychain",
        "hyuskui_keychain",
        &["Security", "LocalAuthentication"],
    );
}`}
          />
        </Step>
        <Step title="Say why in Info.plist">
          <P>
            iOS shows this line the first time the app uses Face ID, and refuses Face ID to an app without one.
          </P>
          <CodeBlock
            lang="xml"
            title="Info.plist"
            code={`<key>NSFaceIDUsageDescription</key>
<string>Face ID unlocks the secrets this app keeps in your Keychain.</string>`}
          />
        </Step>
        <Step title="Sign with an application identifier">
          <P>
            The Keychain refuses an app whose signature has no <Code>application-identifier</Code> (error -34018). A build
            signed with your provisioning profile has one. For an ad-hoc signed Simulator build, embed entitlements the way
            Xcode does, as a section the Simulator reads:
          </P>
          <CodeBlock
            title="build.rs"
            code={`if env::var("TARGET").is_ok_and(|t| t.ends_with("-sim")) {
    println!("cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__entitlements,app/Simulator.entitlements");
}`}
          />
          <CodeBlock
            lang="xml"
            title="app/Simulator.entitlements"
            code={`<dict>
    <key>application-identifier</key>
    <string>FAKETEAMID.com.example.app</string>
    <key>keychain-access-groups</key>
    <array><string>FAKETEAMID.com.example.app</string></array>
</dict>`}
          />
        </Step>
        <Step title="Install the vault">
          <CodeBlock code={`crate::ui::secure_storage::init(crate::ios::keychain::Keychain::new(), cx);`} />
          <P>
            Items are generic passwords under the service <Code>&lt;bundle id&gt;.hyuskui.secure</Code>, with your key as
            the account. A protected item also gets a small unprotected marker under{" "}
            <Code>&lt;bundle id&gt;.hyuskui.secure.protection</Code>, holding only how it is protected, so a read can tell
            an item iOS dropped after a Face ID change (<Code>Invalidated</Code>) from one that was never stored.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            In the Simulator, turn on Features › Face ID › Enrolled, or from a script:
          </P>
          <CodeBlock
            lang="bash"
            code={`xcrun simctl spawn <device> notifyutil -s com.apple.BiometricKit.enrollmentChanged 1
xcrun simctl spawn <device> notifyutil -p com.apple.BiometricKit.enrollmentChanged
# While the prompt is up: a matching face, or one that isn't
xcrun simctl spawn <device> notifyutil -p com.apple.BiometricKit_Sim.pearl.match
xcrun simctl spawn <device> notifyutil -p com.apple.BiometricKit_Sim.pearl.nomatch`}
          />
          <P>
            The Simulator doesn&apos;t invalidate <Code>.biometryCurrentSet</Code> items when enrollment is toggled; check
            that on a device by adding a face in Settings.
          </P>
        </Step>
      </Steps>
    </>
  ),

  "android/keystore": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Add the helpers and androidx.biometric to your Gradle app">
          <P>
            The Keystore and BiometricPrompt work is Java, in <Code>src/android/java</Code>. Compile it into the app and add
            androidx.biometric, whose manifest brings the <Code>USE_BIOMETRIC</Code> permission. Don&apos;t add
            androidx.security&apos;s <Code>EncryptedSharedPreferences</Code>: it is deprecated, and this uses the Keystore
            directly.
          </P>
          <CodeBlock
            lang="kotlin"
            title="app/build.gradle.kts"
            code={`android {
    sourceSets {
        getByName("main") {
            // The folder cargo hyuskui add wrote, relative to this file.
            java.srcDir("../../src/android/java")
        }
    }
}

dependencies {
    implementation("androidx.biometric:biometric:1.1.0")
}`}
          />
        </Step>
        <Step title="Declare the prompt's Activity">
          <P>
            BiometricPrompt needs a <Code>FragmentActivity</Code>, which a <Code>NativeActivity</Code> is not. A
            see-through one opens over the app for each prompt and closes with the answer.
          </P>
          <CodeBlock
            lang="xml"
            title="AndroidManifest.xml"
            code={`<application>
    <activity
        android:name="dev.hyuskui.secure.HyuskuiSecurePrompt"
        android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|keyboardHidden|keyboard|navigation|uiMode|density|locale|layoutDirection|fontScale"
        android:exported="false"
        android:theme="@android:style/Theme.Translucent.NoTitleBar" />
</application>`}
          />
        </Step>
        <Step title="Keep the helpers in release builds">
          <P>
            Rust finds the helper by name through JNI and Android starts the Activity by name, neither of which R8 can see.
            With <Code>isMinifyEnabled</Code> on, keep them:
          </P>
          <CodeBlock lang="txt" title="app/proguard-rules.pro" code={`-keep class dev.hyuskui.secure.** { *; }`} />
        </Step>
        <Step title="Install the vault">
          <CodeBlock code={`crate::ui::secure_storage::init(crate::android::keystore::Keystore::new().title("Unlock Wallet"), cx);`} />
          <P>
            The title heads every BiometricPrompt; the reason passed to <Code>get</Code> goes under it. Unprotected items
            share one AES-256-GCM Keystore key per accessibility. Each protected item gets its own RSA-2048 key pair: the
            value is sealed with a fresh AES key, and that key is wrapped with the public half, so storing never prompts.
            Reading unwraps it with the private half inside the prompt. Each item&apos;s name is bound in as GCM associated
            data, so a file copied under another name won&apos;t open.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            On the emulator, set a screen lock, enroll a fingerprint in Settings › Security, and touch the virtual sensor
            while the prompt is up:
          </P>
          <CodeBlock
            lang="bash"
            code={`adb shell locksettings set-pin 1234
# Settings › Security & privacy › Device unlock › Fingerprint, then for each touch it asks for:
adb -e emu finger touch 1
# Later, at a prompt: finger 1 matches, finger 2 doesn't
adb -e emu finger touch 1
adb -e emu finger touch 2
# Afterwards
adb shell locksettings clear --old 1234`}
          />
        </Step>
      </Steps>
    </>
  ),

  "ios/biometric_lock": (
    <>
      <H2>Set up</H2>
      <P>
        The lock draws the screen; the{" "}
        <Link href="/docs/ios/keychain" className={link}>
          Keychain
        </Link>{" "}
        keeps the secret. Install it, store the secret with <Code>Protection::Biometrics</Code>, and wire Unlock to{" "}
        <Code>secure_storage::get</Code>, passing back the error it returns. The{" "}
        <Link href="/docs/components/secure-storage" className={link}>
          secure storage
        </Link>{" "}
        page covers what is hardware-backed and what invalidates an item.
      </P>
    </>
  ),

  "android/biometric_lock": (
    <>
      <H2>Set up</H2>
      <P>
        The lock draws the screen; the{" "}
        <Link href="/docs/android/keystore" className={link}>
          Keystore
        </Link>{" "}
        keeps the secret. Install it, store the secret with <Code>Protection::Biometrics</Code>, and wire Unlock to{" "}
        <Code>secure_storage::get</Code>, passing back the error it returns. The{" "}
        <Link href="/docs/components/secure-storage" className={link}>
          secure storage
        </Link>{" "}
        page covers what is hardware-backed and what invalidates an item.
      </P>
    </>
  ),
  haptics: (
    <>
      <H2>How it fits together</H2>
      <P>
        Code calls <Code>haptics::impact</Code>, <Code>selection</Code> or <Code>notification</Code>, and the backend the
        app installed at startup plays it. Install one per platform:
      </P>
      <CodeBlock
        code={`// iOS: UIKit's feedback generators
crate::ui::haptics::init(crate::ios::haptics::Taptic, cx);

// Android: haptic feedback constants, and the vibrator where none fits
crate::ui::haptics::init(crate::android::haptics::Vibrator, cx);`}
      />
      <CodeBlock
        code={`use crate::ui::haptics::{self, Impact, Notification};

haptics::impact(Impact::Medium, cx);              // a card snapped into place
haptics::selection(cx);                           // a picker moved a step
haptics::notification(Notification::Success, cx); // the payment went through`}
      />
      <HapticsTable />
      <P>
        Without a backend every call does nothing, so desktop and web builds can share the code. The iOS set plays what
        UIKit plays: a light tap as a switch flips, a tick when a segmented control or stepper changes, a bump when a swipe
        row&apos;s actions come all the way out or a sheet settles on another detent, and success when the QR scanner
        reads a code. The Android switch, swipe to dismiss row, time picker and QR scanner do the same with
        Android&apos;s own haptics. Each takes <Code>.haptics(false)</Code>, and <Code>haptics::set_enabled(false, cx)</Code>{" "}
        silences the whole app, for example from a setting.
      </P>
      <P>
        The backends: <Link href="/docs/ios/haptics" className={link}>iOS</Link> and{" "}
        <Link href="/docs/android/haptics" className={link}>Android</Link>.
      </P>
    </>
  ),

  nfc: (
    <>
      <H2>How it fits together</H2>
      <P>
        Code calls <Code>nfc::read</Code> or <Code>nfc::write</Code>, and the backend the app installed at startup shows
        the scanning sheet and talks to the tag. Install one per platform:
      </P>
      <CodeBlock
        code={`// iOS: Core NFC
crate::ui::nfc::init(crate::ios::nfc::CoreNfc, cx);

// Android: NfcAdapter in reader mode
crate::ui::nfc::init(crate::android::nfc::NfcAdapter, cx);`}
      />
      <CodeBlock
        code={`use crate::ui::nfc::{self, Availability, Message};

// Read the next tag that comes near.
if nfc::availability(cx) == Availability::Ready {
    let read = nfc::read(cx);
    cx.spawn(async move |cx| match read.await {
        Ok(tag) => println!("{:?}", tag.message.link_value()),
        Err(error) => println!("{error}"),
    })
    .detach();
}`}
      />
      <CodeBlock
        code={`// Or write a link that opens this app on /nfc/42 when someone taps the tag.
let message = Message::app_link("https://example.com/nfc/42", Some("com.example.app"));
nfc::write(message, cx).detach();`}
      />
      <P>
        One read or write runs at a time: starting another cancels the first, which fails with{" "}
        <Code>NfcError::Cancelled</Code>. A write cancelled at the last moment may still have reached the tag, so read
        it back when that matters.
      </P>
      <P>
        A tag holds an NDEF message: links, text, and on Android an app record. <Code>Message</Code> encodes and decodes
        it in Rust, so both platforms read and write the same bytes, and <Code>message.size()</Code> says how much of
        the tag it takes before you write. A write that doesn&apos;t fit a formatted tag fails with{" "}
        <Code>NfcError::TooLarge</Code> before it touches the tag.
      </P>
      <H3>Open your app on tap</H3>
      <P>
        Write a link to a domain your app already owns as a Universal Link (iOS) and App Link (Android), with{" "}
        <Code>Message::app_link</Code>. With the app closed, a tap opens it and{" "}
        <Link href="/docs/components/deep-links" className={link}>deep links</Link> hands the link to your router, the
        same as a tapped web link. On iPhone XS and later the system reads tags in the background and offers to open the
        app; it needs an https Universal Link, so a custom scheme won&apos;t open it. Up to Android 15 the app record opens
        your app even where the link isn&apos;t verified, and its Play Store page where the app isn&apos;t installed.
        From Android 16 a tag&apos;s web link opens like any tapped link, so verify it as an App Link with{" "}
        <Code>assetlinks.json</Code> or it may open in the browser; Android 17 first asks with a notification.
        Without the app, an iPhone opens the link in the browser, so give the page something to show.
      </P>
      <P>
        Tags are written by anyone who can reach them with a phone. Route what you read through a{" "}
        <Code>deep_links::Router</Code> that takes only your domain and paths, and never let a tag do more than open a
        screen.
      </P>
      <P>
        The preview above keeps a pretend tag as bytes and runs the same encoder and decoder; previews of the iOS and
        Android sets use <Code>DemoNfc</Code>, a pretend tag a moment away. Without a backend,{" "}
        <Code>availability</Code> is <Code>Unsupported</Code> and every read or write fails with{" "}
        <Code>NfcError::Unsupported</Code>, so desktop and web builds share the code. The backends:{" "}
        <Link href="/docs/ios/nfc" className={link}>iOS</Link> and{" "}
        <Link href="/docs/android/nfc" className={link}>Android</Link>.
      </P>
    </>
  ),

  share: (
    <>
      <H2>How it fits together</H2>
      <P>Install the platform&apos;s share sheet once at startup, then share from a button:</P>
      <CodeBlock
        code={`// iOS: UIActivityViewController
crate::ui::share::init(crate::ios::share::ActivitySheet, cx);

// Android: the Sharesheet, through Intent.createChooser
crate::ui::share::init(crate::android::share::Sharesheet, cx);`}
      />
      <CodeBlock
        code={`use crate::ui::share::{self, Share, ShareOutcome};

let item = Share::url("https://hyuskui.com/blog/designing-for-the-thumb")
    .text("Designing for the thumb")
    .subject("Designing for the thumb") // Mail's subject line
    .anchor(button_bounds);             // where the iPad popover points
let shared = share::share(item, cx);
cx.spawn(async move |_, _| match shared.await {
    Ok(ShareOutcome::Shared { to }) => { /* to: "com.apple.UIKit.activity.Mail", or a package */ }
    Ok(ShareOutcome::Dismissed | ShareOutcome::Unknown) => {}
    Err(error) => { /* no share sheet in this build */ }
})
.detach();`}
      />
      <P>
        iOS says whether the share finished and to which activity. Android names the app that was picked, but not a
        dismissal or the sheet&apos;s own Copy and Nearby Share actions, which come back as <Code>Unknown</Code>. Without
        a backend <Code>share</Code> answers <Code>Unavailable</Code>; <Code>share::available(cx)</Code> lets a desktop
        or web build hide its Share button.
      </P>
      <P>
        The backends: <Link href="/docs/ios/share" className={link}>iOS</Link> and{" "}
        <Link href="/docs/android/share" className={link}>Android</Link>.
      </P>
    </>
  ),

  review: (
    <>
      <H2>How it fits together</H2>
      <P>Install the store&apos;s review prompt once at startup, then ask at a good moment:</P>
      <CodeBlock
        code={`// iOS: StoreKit's rating prompt
crate::ui::review::init(crate::ios::review::StoreReview, cx);

// Android: the Google Play In-App Review API
crate::ui::review::init(crate::android::review::PlayReview, cx);

// After the third finished workout, a sent invoice, a goal reached:
crate::ui::review::request_review(cx).detach();`}
      />
      <H2>Quotas</H2>
      <P>
        The store decides whether anything appears, and never says whether it did or what the person chose.{" "}
        <Code>Ok</Code> means only that the store was asked.
      </P>
      <ul className="ml-6 flex list-disc flex-col gap-2 leading-7 text-foreground/90">
        <li>
          iOS shows the prompt at most three times in 365 days per app, and never if the person turned off In-App Ratings
          &amp; Reviews. Development builds show it every time with Submit turned off; TestFlight builds never show it.
        </li>
        <li>
          Google Play applies its own quota, which it doesn&apos;t publish, and shows the card only to an app it installed.
          A sideloaded or emulator build finishes the flow with nothing on screen.
        </li>
      </ul>
      <H2>When to ask</H2>
      <P>
        Ask after something went well, once the person has used the app enough to have an opinion, and not in the middle
        of a task. Never put it behind a button that promises a review, such as Rate this app: the button may do nothing.
        For a review on demand, open your store page instead.
      </P>
      <P>
        The backends: <Link href="/docs/ios/review" className={link}>iOS</Link> and{" "}
        <Link href="/docs/android/review" className={link}>Android</Link>.
      </P>
    </>
  ),

  "ios/haptics": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the Swift file in build.rs">
          <SwiftStep what="UIKit's feedback generators run in a small Swift file." />
          <CodeBlock title="build.rs" code={swiftBuildRs("HyuskuiHaptics.swift", "HyuskuiHaptics", "hyuskui_haptics", ["UIKit"])} />
        </Step>
        <Step title="Install the backend">
          <CodeBlock code={`crate::ui::haptics::init(crate::ios::haptics::Taptic, cx);`} />
          <P>
            Impacts play <Code>UIImpactFeedbackGenerator</Code> in its five styles, selection plays{" "}
            <Code>UISelectionFeedbackGenerator</Code>, and success, warning and error play{" "}
            <Code>UINotificationFeedbackGenerator</Code>. Each generator is kept and prepared again after it plays, so the
            next tap starts without delay.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            Feel them on an iPhone. The Simulator and iPads have no Taptic Engine, so calls run and nothing is felt, and
            people who turned off System Haptics in Settings feel nothing either.
          </P>
        </Step>
      </Steps>
      <HapticsTable />
    </>
  ),

  "ios/nfc": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the Swift file in build.rs">
          <SwiftStep what="Core NFC's reader session runs in a small Swift file." />
          <CodeBlock title="build.rs" code={swiftBuildRs("HyuskuiNfc.swift", "HyuskuiNfc", "hyuskui_nfc", ["CoreNFC"])} />
        </Step>
        <Step title="Turn on NFC for the App ID">
          <P>
            At developer.apple.com, under Identifiers, tick NFC Tag Reading for your App ID, then make a new
            provisioning profile: an older one doesn&apos;t carry the capability. Sign with this entitlement, for example
            by naming the file in <Code>entitlements</Code> under <Code>[package.metadata.hyuskui.ios]</Code> for{" "}
            <Link href="/docs/cli" className={link}>cargo hyuskui dev and deploy</Link>. List <Code>TAG</Code> only: App
            Store Connect rejects an upload that also lists <Code>NDEF</Code> (ITMS-90778).
          </P>
          <CodeBlock
            lang="xml"
            title="App.entitlements"
            code={`<key>com.apple.developer.nfc.readersession.formats</key>
<array>
    <string>TAG</string>
</array>`}
          />
        </Step>
        <Step title="Say why in Info.plist">
          <P>The scanning sheet shows this line. Without it the session fails as soon as it starts.</P>
          <CodeBlock
            lang="xml"
            title="Info.plist"
            code={`<key>NFCReaderUsageDescription</key>
<string>Reads and writes NFC tags you hold near your iPhone.</string>`}
          />
        </Step>
        <Step title="Open the app from a tag">
          <P>
            Tick Associated Domains for the App ID too, sign with your domain, and serve{" "}
            <Code>/.well-known/apple-app-site-association</Code> listing the tag paths, as for any{" "}
            <Link href="/docs/components/deep-links" className={link}>Universal Link</Link>. On iPhone XS and later the
            system reads tags in the background, with the app closed, and shows a banner that opens the app on the link.
          </P>
          <CodeBlock
            lang="xml"
            title="App.entitlements"
            code={`<key>com.apple.developer.associated-domains</key>
<array>
    <string>applinks:example.com</string>
</array>`}
          />
        </Step>
        <Step title="Install the backend">
          <CodeBlock code={`crate::ui::nfc::init(crate::ios::nfc::CoreNfc, cx);`} />
          <P>
            Each read or write opens the system&apos;s scanning sheet, connects to the first tag that comes near, asks
            for its NDEF status and reads it or writes your message. The result arrives once, before the sheet closes.
            A new read or write cancels the one in progress, and iOS sometimes needs a second between sessions, so a
            busy system is tried again once.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            Use an iPhone 7 or later and a tag such as an NTAG215 sticker. The Simulator and iPads have no NFC, so{" "}
            <Code>availability</Code> says <Code>Unsupported</Code> and the example says so. Hold the tag to the top of
            the iPhone, near the camera.
          </P>
        </Step>
      </Steps>
    </>
  ),

  "ios/share": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the Swift file in build.rs">
          <SwiftStep what="UIActivityViewController is presented by a small Swift file." />
          <CodeBlock title="build.rs" code={swiftBuildRs("HyuskuiShare.swift", "HyuskuiShare", "hyuskui_share", ["UIKit", "LinkPresentation"])} />
        </Step>
        <Step title="Install the backend">
          <CodeBlock code={`crate::ui::share::init(crate::ios::share::ActivitySheet, cx);`} />
        </Step>
        <Step title="Point the iPad popover at the button">
          <P>
            On iPad the sheet is a popover, and UIKit requires it to point somewhere. Pass the Share button&apos;s bounds in
            window coordinates with <Code>Share::anchor</Code>; read them with a <Code>canvas</Code> laid over the button,
            as the example does. Without an anchor the popover sits in the middle of the window with no arrow.
          </P>
        </Step>
      </Steps>
      <P>
        The answer says whether the share finished, and the activity it went to, such as{" "}
        <Code>com.apple.UIKit.activity.Mail</Code> or <Code>com.apple.UIKit.activity.CopyToPasteboard</Code>. Text and
        the link go as separate items, so Messages shows the link&apos;s preview and Copy copies both.
      </P>
    </>
  ),

  "ios/review": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Compile the Swift file in build.rs">
          <SwiftStep what="StoreKit's review prompt is asked for in a small Swift file." />
          <CodeBlock title="build.rs" code={swiftBuildRs("HyuskuiReview.swift", "HyuskuiReview", "hyuskui_review", ["StoreKit"])} />
        </Step>
        <Step title="Install the backend">
          <CodeBlock code={`crate::ui::review::init(crate::ios::review::StoreReview, cx);`} />
          <P>
            On iOS 16 and later it calls <Code>AppStore.requestReview(in:)</Code> with the active window scene; on iOS 15,{" "}
            <Code>SKStoreReviewController.requestReview(in:)</Code>.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            A development build, on the Simulator or a device, shows the prompt on every request with Submit turned off.
            TestFlight builds never show it. In the App Store it appears at most three times in 365 days.
          </P>
        </Step>
      </Steps>
      <P>
        Ask after a success, never from a Rate button: see <Link href="/docs/components/review" className={link}>Review</Link>{" "}
        for the quotas and when to ask.
      </P>
    </>
  ),

  "android/haptics": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Add the helper to your Gradle app">
          <P>
            The haptics play from Java, in <Code>src/android/java</Code>, on the UI thread. Compile it into the app.
          </P>
          <CodeBlock lang="kotlin" title="app/build.gradle.kts" code={JAVA_SOURCES} />
        </Step>
        <Step title="Declare the vibrator">
          <P>
            Most haptics play through <Code>View.performHapticFeedback</Code>, which needs no permission and follows the
            Touch feedback setting. A warning, and success or error before Android 11, have no haptic feedback constant and
            use the vibrator&apos;s predefined effects, which need <Code>VIBRATE</Code>. It&apos;s granted at install; without
            it success plays a click, and warning or error a long press.
          </P>
          <CodeBlock lang="xml" title="AndroidManifest.xml" code={`<uses-permission android:name="android.permission.VIBRATE" />`} />
        </Step>
        <Step title="Keep the helper in release builds">
          <P>
            Rust finds the helper by name through JNI, which R8 can&apos;t see. With <Code>isMinifyEnabled</Code> on, keep
            it:
          </P>
          <CodeBlock lang="txt" title="app/proguard-rules.pro" code={`-keep class dev.hyuskui.haptics.HyuskuiHaptics { public static *; }`} />
        </Step>
        <Step title="Install the backend">
          <CodeBlock code={`crate::ui::haptics::init(crate::android::haptics::Vibrator, cx);`} />
          <P>
            Selection plays <Code>SEGMENT_TICK</Code> (<Code>CLOCK_TICK</Code> before Android 14), success{" "}
            <Code>CONFIRM</Code>, error <Code>REJECT</Code>, a switch <Code>TOGGLE_ON</Code> or <Code>TOGGLE_OFF</Code>, and
            a swipe&apos;s action point <Code>GESTURE_THRESHOLD_ACTIVATE</Code>. Impacts use the nearest clicks:{" "}
            <Code>CONTEXT_CLICK</Code>, <Code>VIRTUAL_KEY</Code>, <Code>LONG_PRESS</Code>. Older versions fall back to the
            closest constant, or a vibration for success and error before Android 11.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            The emulator has no motor, but it logs each one: <Code>adb shell dumpsys vibrator_manager</Code> lists recent
            vibrations with their effect and the app that played them.
          </P>
        </Step>
      </Steps>
      <HapticsTable />
    </>
  ),

  "android/nfc": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Add the helper to your Gradle app">
          <P>
            Tags are read and written from Java, in <Code>src/android/java</Code>, on the reader&apos;s own thread. Compile
            it into the app.
          </P>
          <CodeBlock lang="kotlin" title="app/build.gradle.kts" code={JAVA_SOURCES} />
        </Step>
        <Step title="Declare NFC">
          <P>
            The permission is granted at install. <Code>required=&quot;false&quot;</Code> keeps the app installable on
            phones without NFC, where <Code>availability</Code> says <Code>Unsupported</Code>.
          </P>
          <CodeBlock
            lang="xml"
            title="AndroidManifest.xml"
            code={`<uses-permission android:name="android.permission.NFC" />
<uses-feature android:name="android.hardware.nfc" android:required="false" />`}
          />
        </Step>
        <Step title="Open the app from a tag">
          <P>
            Add your tag links to the <Link href="/docs/android/deep-links" className={link}>deep links</Link> activity.
            Before Android 16 a tapped tag arrives as <Code>NDEF_DISCOVERED</Code>; from 16 a web link arrives as{" "}
            <Code>VIEW</Code>, so list the path in your verified App Links filter too. Android 17 first shows a
            notification to open the link, which the person taps.
          </P>
          <CodeBlock
            lang="xml"
            title="AndroidManifest.xml"
            code={`<activity android:name="dev.hyuskui.links.HyuskuiLinkActivity" ...>
    <intent-filter android:autoVerify="true">
        <action android:name="android.intent.action.VIEW" />
        <category android:name="android.intent.category.DEFAULT" />
        <category android:name="android.intent.category.BROWSABLE" />
        <data android:scheme="https" />
        <data android:host="example.com" />
        <data android:pathPrefix="/nfc" />
    </intent-filter>
    <intent-filter>
        <action android:name="android.nfc.action.NDEF_DISCOVERED" />
        <category android:name="android.intent.category.DEFAULT" />
        <data android:scheme="https" />
        <data android:host="example.com" />
        <data android:pathPrefix="/nfc" />
    </intent-filter>
</activity>`}
          />
          <P>
            Write tags with <Code>Message::app_link(url, Some(&amp;package))</Code>, taking the package from{" "}
            <Code>android::nfc::package_name()</Code> so debug and release builds each write their own. The app record
            makes Android open your app for that tag even without a verified link, and its Play Store page where it
            isn&apos;t installed.
          </P>
        </Step>
        <Step title="Keep the helper in release builds">
          <P>
            Rust finds the helper by name through JNI, which R8 can&apos;t see. With <Code>isMinifyEnabled</Code> on, keep
            it:
          </P>
          <CodeBlock
            lang="txt"
            title="app/proguard-rules.pro"
            code={`-keep class dev.hyuskui.nfc.HyuskuiNfc { public static *; native <methods>; }`}
          />
        </Step>
        <Step title="Install the backend">
          <CodeBlock code={`crate::ui::nfc::init(crate::android::nfc::NfcAdapter, cx);`} />
          <P>
            A read or write turns on reader mode for the activity until a tag comes near, then reads it with{" "}
            <Code>Ndef</Code>, or formats a blank tag with <Code>NdefFormatable</Code>. Android has no scanning sheet, so
            show <Code>android::nfc::ScanSheet</Code> while one runs, as the example does. After a tag, Android is told to
            ignore it for a moment, so lifting the phone away doesn&apos;t open the link you just wrote. Check{" "}
            <Code>availability</Code> again when the app comes back to the front: for <Code>Off</Code>,{" "}
            <Code>nfc::open_settings</Code> opens NFC settings.
          </P>
        </Step>
        <Step title="Test it">
          <P>
            Use a phone and a tag such as an NTAG215 sticker: the emulator has no NFC, so the example says there&apos;s
            none. Hold the tag to the back of the phone, near the camera on most, and keep it there until the sheet
            says it&apos;s done.
          </P>
        </Step>
      </Steps>
    </>
  ),

  "android/share": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Add the helper to your Gradle app">
          <P>
            The Sharesheet opens from Java, in <Code>src/android/java</Code>. Compile it into the app with AndroidX Core,
            which keeps the receiver for the picked app private on every Android version. No permission or manifest
            entry is needed.
          </P>
          <CodeBlock
            lang="kotlin"
            title="app/build.gradle.kts"
            code={`${JAVA_SOURCES}

dependencies {
    implementation("androidx.core:core:1.13.1")
}`}
          />
        </Step>
        <Step title="Keep the helper in release builds">
          <CodeBlock lang="txt" title="app/proguard-rules.pro" code={`-keep class dev.hyuskui.share.HyuskuiShare { public static *; }`} />
        </Step>
        <Step title="Install the backend">
          <CodeBlock code={`crate::ui::share::init(crate::android::share::Sharesheet, cx);`} />
        </Step>
      </Steps>
      <P>
        It sends <Code>ACTION_SEND</Code> as <Code>text/plain</Code>, with the text and link in <Code>EXTRA_TEXT</Code> and
        the subject in <Code>EXTRA_SUBJECT</Code> and as the sheet&apos;s preview title. The chooser reports the app that was
        picked through an <Code>IntentSender</Code>; when the sheet closes without one, the answer is <Code>Unknown</Code>.
      </P>
    </>
  ),

  "android/review": (
    <>
      <H2>Set up</H2>
      <Steps>
        <Step title="Add the helper and Play's review library">
          <P>
            The review flow runs in Java, in <Code>src/android/java</Code>, with Google Play&apos;s In-App Review library.
          </P>
          <CodeBlock
            lang="kotlin"
            title="app/build.gradle.kts"
            code={`${JAVA_SOURCES}

dependencies {
    implementation("com.google.android.play:review:2.0.2")
}`}
          />
        </Step>
        <Step title="Keep the helper in release builds">
          <CodeBlock lang="txt" title="app/proguard-rules.pro" code={`-keep class dev.hyuskui.review.HyuskuiReview { public static *; }`} />
        </Step>
        <Step title="Install the backend">
          <CodeBlock code={`crate::ui::review::init(crate::android::review::PlayReview, cx);`} />
        </Step>
        <Step title="Test it">
          <P>
            Play shows the card only to an app it installed. Upload a build to internal app sharing or an internal testing
            track and install it from Play on a device signed in to the Play Store. A sideloaded or emulator build runs the
            flow and shows nothing; a device without the Play Store answers that it&apos;s missing.
          </P>
        </Step>
      </Steps>
      <P>
        Ask after a success, never from a Rate button: see <Link href="/docs/components/review" className={link}>Review</Link>{" "}
        for the quotas and when to ask.
      </P>
    </>
  ),
};
