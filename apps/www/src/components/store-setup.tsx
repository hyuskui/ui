import Link from "next/link";

import { CodeBlock } from "@/components/code-block";
import { Code, H2, P, Step, Steps } from "@/components/docs-page";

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
 * backends and the QR scanners' native camera code. The stores have nothing to look at, so their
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
};
