//! Google Play Billing behind `crate::ui::payments::Store`, so the Android paywall sells real
//! subscriptions. Install it once at startup:
//!
//! ```ignore
//! crate::ui::payments::init(crate::android::play_billing::PlayStore::new(), cx);
//! ```
//!
//! The Billing work lives in a Java class, `dev.hyuskui.billing.HyuskuiPlayBilling`, that your
//! Gradle app compiles with `com.android.billingclient:billing:9.2.1`. Rust starts each request
//! through JNI and polls for the answer on GPUI's thread, so no Billing callback ever runs Rust on
//! a Java thread. See /docs/android/play-billing for the Java file, the Gradle lines and the R8 rule.
//!
//! Purchases are acknowledged on the device, so Play doesn't refund them after three days. A
//! server that grants access should still verify the purchase token with the Play Developer API.
#![cfg(target_os = "android")]

use std::time::Duration;

use gpui::{App, AsyncApp, SharedString, Task};
use gpui_mobile::android::jni as host;
use jni::JValue;
use jni::signature::MethodSignature;
use jni::strings::JNIStr;

use crate::ui::payments::{Outcome, Period, Product, Purchase, Store, StoreError};

const CLASS: &str = "dev.hyuskui.billing.HyuskuiPlayBilling";
const POLL: Duration = Duration::from_millis(50);

/// Sells through Google Play. Products are the subscription and one-time product IDs set up in
/// the Play Console; each subscription sells its base plan.
#[derive(Clone, Copy, Default)]
pub struct PlayStore;

impl PlayStore {
    pub fn new() -> Self {
        Self
    }
}

impl Store for PlayStore {
    fn products(&self, ids: &[SharedString], cx: &mut App) -> Task<Result<Vec<Product>, StoreError>> {
        let joined = ids.iter().map(|id| id.as_ref()).collect::<Vec<_>>().join("\n");
        let order: Vec<SharedString> = ids.to_vec();
        let request = start(jni::jni_str!("queryProducts"), &jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)I"), &[&joined]);
        cx.spawn(async move |cx: &mut AsyncApp| {
            let (status, rows) = answer(request?, cx).await?;
            if status != "ok" {
                return Err(StoreError::Failed("Google Play sent an answer this app can't read.".into()));
            }
            let mut products: Vec<Product> = rows.iter().filter_map(|row| product(row)).collect();
            // Keep the order the app asked for.
            products.sort_by_key(|p| order.iter().position(|id| *id == p.id).unwrap_or(usize::MAX));
            Ok(products)
        })
    }

    fn purchase(&self, product: &Product, cx: &mut App) -> Task<Result<Outcome, StoreError>> {
        let token = product.offer_token.clone().unwrap_or_default();
        let request = start(
            jni::jni_str!("purchase"),
            &jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;)I"),
            &[&product.id, &token],
        );
        cx.spawn(async move |cx: &mut AsyncApp| {
            let (status, rows) = answer(request?, cx).await?;
            match status.as_str() {
                "cancelled" => Ok(Outcome::Cancelled),
                "pending" => Ok(Outcome::Pending),
                "purchased" => rows
                    .first()
                    .and_then(|row| purchase(row))
                    .map(Outcome::Purchased)
                    .ok_or_else(|| StoreError::Failed("Google Play didn't say what was bought.".into())),
                _ => Err(StoreError::Failed("Google Play sent an answer this app can't read.".into())),
            }
        })
    }

    /// Also acknowledges anything bought but not yet acknowledged, such as a pending payment that
    /// cleared while the app was closed, which [`crate::ui::payments::init`] runs at launch.
    fn restore(&self, cx: &mut App) -> Task<Result<Vec<Purchase>, StoreError>> {
        let request = start(jni::jni_str!("restore"), &jni::jni_sig!("(Landroid/app/Activity;)I"), &[]);
        cx.spawn(async move |cx: &mut AsyncApp| {
            let (_, rows) = answer(request?, cx).await?;
            Ok(rows.iter().filter_map(|row| purchase(row)).collect())
        })
    }

    fn manage(&self, _cx: &mut App) {
        let result = host::with_env(|env| {
            let activity = host::activity(env)?;
            let class = host::find_app_class(env, CLASS)?;
            let none = env.new_string("").map_err(|e| e.to_string())?;
            env.call_static_method(
                &class,
                jni::jni_str!("manage"),
                jni::jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)V"),
                &[JValue::Object(&activity), JValue::Object(&none)],
            )
            .map(|_| ())
            .map_err(|e| {
                env.exception_clear();
                e.to_string()
            })
        });
        if let Err(e) = result {
            log::error!("Couldn't open Play subscriptions: {e}");
        }
    }

    fn name(&self) -> &'static str {
        "Google Play"
    }
}

/// Starts a request on the Java side and returns its id. Every method takes the Activity first,
/// then the given strings.
fn start(name: &JNIStr, signature: &MethodSignature, args: &[&str]) -> Result<i32, StoreError> {
    host::with_env(|env| {
        let activity = host::activity(env)?;
        let class = host::find_app_class(env, CLASS)?;
        let strings = args.iter().map(|s| env.new_string(*s)).collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
        let mut values = vec![JValue::Object(&activity)];
        values.extend(strings.iter().map(|s| JValue::Object(s)));
        env.call_static_method(&class, name, signature, &values)
            .and_then(|v| v.i())
            .map_err(|e| {
                env.exception_clear();
                e.to_string()
            })
    })
    .map_err(|e| {
        log::error!("Play Billing: {e}");
        StoreError::Unavailable(
            "Google Play Billing isn't in this build. Add the Java helper and the billing dependency.".into(),
        )
    })
}

/// Waits for request `id`'s answer: its status line and its records, each split on tabs.
async fn answer(id: i32, cx: &mut AsyncApp) -> Result<(String, Vec<Vec<String>>), StoreError> {
    loop {
        let text = host::with_env(|env| {
            let class = host::find_app_class(env, CLASS)?;
            let value = env
                .call_static_method(&class, jni::jni_str!("take"), jni::jni_sig!("(I)Ljava/lang/String;"), &[
                    JValue::Int(id),
                ])
                .and_then(|v| v.l())
                .map_err(|e| {
                    env.exception_clear();
                    e.to_string()
                })?;
            Ok((!value.is_null()).then(|| host::get_string(env, &value)))
        })
        .map_err(|e| StoreError::Failed(e.into()))?;
        if let Some(text) = text {
            let mut lines = text.lines();
            let status = lines.next().unwrap_or_default().to_string();
            let rows: Vec<Vec<String>> = lines
                .filter(|l| !l.is_empty())
                .map(|l| l.split('\t').map(str::to_string).collect())
                .collect();
            if status == "error" {
                let row = rows.first();
                let code = row.and_then(|r| r.first()).and_then(|c| c.parse().ok()).unwrap_or(6);
                let detail = row.and_then(|r| r.get(1)).cloned().unwrap_or_default();
                return Err(error(code, &detail));
            }
            return Ok((status, rows));
        }
        cx.background_executor().timer(POLL).await;
    }
}

/// id, title, formatted price, micros, currency, ISO 8601 billing period, offer token.
fn product(row: &[String]) -> Option<Product> {
    let [id, title, price, micros, currency, period, token] = row else { return None };
    let mut product = Product::new(id.clone(), title.clone(), micros.parse().ok()?, currency.clone());
    // Play formats the price for the buyer's locale; keep its text over ours.
    product.price = price.clone().into();
    product.period = match period.as_str() {
        "P1W" | "P7D" => Some(Period::Week),
        "P1M" | "P4W" => Some(Period::Month),
        "P1Y" | "P12M" => Some(Period::Year),
        _ => None,
    };
    product.offer_token = (!token.is_empty()).then(|| token.clone().into());
    Some(product)
}

fn purchase(row: &[String]) -> Option<Purchase> {
    let [product_id, transaction_id] = row else { return None };
    Some(Purchase { product_id: product_id.clone().into(), transaction_id: transaction_id.clone().into() })
}

/// Turns a `BillingResponseCode` into words for the paywall.
fn error(code: i32, detail: &str) -> StoreError {
    log::warn!("Play Billing answered {code}: {detail}");
    match code {
        // BILLING_UNAVAILABLE: no Play account on the device, or Play can't bill in this country.
        3 => StoreError::Unavailable("Sign in to the Play Store on this device and try again.".into()),
        // SERVICE_UNAVAILABLE, SERVICE_DISCONNECTED, NETWORK_ERROR
        2 | -1 | 12 => {
            StoreError::Unavailable("Couldn't reach Google Play. Check your connection and try again.".into())
        }
        // FEATURE_NOT_SUPPORTED
        -2 => StoreError::Unavailable("This device's Play Store can't sell subscriptions.".into()),
        // ITEM_ALREADY_OWNED
        7 => StoreError::Failed("You already own this. Tap Restore purchases.".into()),
        // ITEM_UNAVAILABLE
        4 => StoreError::Failed("This plan isn't for sale right now.".into()),
        // DEVELOPER_ERROR, ERROR and the rest
        _ => StoreError::Failed("Google Play couldn't finish the purchase. Try again.".into()),
    }
}
