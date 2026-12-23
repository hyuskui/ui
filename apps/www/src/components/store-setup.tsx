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

/**
 * Setup for the payment pieces that have nothing to look at: the purchase API and the three store
 * backends. Their pages show these steps and every file in place of a live preview.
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

const SERVER = `import express from "express";
import Stripe from "stripe";

const stripe = new Stripe(process.env.STRIPE_SECRET_KEY!);
const app = express();

// Only these prices are for sale, and only these pages may receive the buyer back.
const PRICES = new Set(["price_yearly", "price_monthly"]);
const APP_ORIGINS = new Set(["https://app.example.com"]);
const safeReturn = (url?: string) => (url && APP_ORIGINS.has(new URL(url).origin) ? url : undefined);

// Stripe signs webhooks over the raw body, so this route reads it before express.json().
app.post("/billing/webhook", express.raw({ type: "application/json" }), async (req, res) => {
  const event = stripe.webhooks.constructEvent(req.body, req.header("stripe-signature")!, process.env.STRIPE_WEBHOOK_SECRET!);
  if (event.type === "checkout.session.completed" || event.type === "checkout.session.async_payment_succeeded") {
    const session = event.data.object;
    if (session.payment_status === "paid") await grantAccess(session.client_reference_id!, session.id);
  }
  if (event.type === "customer.subscription.deleted") await revokeAccess(event.data.object.customer as string);
  res.sendStatus(200);
});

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
        never unlocks anything. <Code>payments::owns(id, cx)</Code> answers whether the buyer has a product; it starts
        empty each launch, so call <Code>restore</Code> on a flow, or check with your server, to learn what they bought
        before.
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
            base plan, at the price Play formats for the buyer.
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
            Product IDs are the ones you set up in App Store Connect. Restore Purchases calls <Code>AppStore.sync()</Code>,
            which Apple asks apps to do only when the buyer taps it, as the paywall does.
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
        Renewals and Ask to Buy approvals that arrive later are finished too. If a server grants access, have it check the
        transaction with the App Store Server API.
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
            GPUI has none by default, so install any <Code>http_client::HttpClient</Code> the same way.
          </P>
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
};
