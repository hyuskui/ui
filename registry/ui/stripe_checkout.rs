//! Stripe Checkout behind `crate::ui::payments::Store`, for desktop and web apps. The app never
//! holds a Stripe key: it talks to your server, which creates Checkout Sessions with the secret
//! key and grants access from Stripe's webhook.
//!
//! ```ignore
//! let store = StripeCheckout::new("https://api.example.com/billing")
//!     .header("Authorization", format!("Bearer {token}"))
//!     .products(vec![
//!         Product::new("price_yearly", "Inbox Pro", 29_990_000, "USD").period(Period::Year),
//!         Product::new("price_monthly", "Inbox Pro", 4_990_000, "USD").period(Period::Month),
//!     ]);
//! crate::ui::payments::init(store, cx);
//! ```
//!
//! Product IDs are Stripe price IDs. Your server answers four requests, all JSON:
//!
//! - `POST /checkout` with `{ "price", "return_url" }` creates a Checkout Session and answers
//!   `{ "id", "url" }`. `return_url` is set on the web only: send the buyer back there with
//!   `?stripe_session={CHECKOUT_SESSION_ID}` on success, and to it unchanged on cancel.
//! - `GET /checkout/{id}` answers `{ "status", "payment_status", "price" }`, as Stripe reports
//!   the session.
//! - `GET /purchases` answers `{ "purchases": [{ "price", "id" }] }`: what the signed-in buyer
//!   owns now.
//! - `POST /portal` with `{ "return_url" }` answers `{ "url" }` for Stripe's customer portal.
//!
//! On desktop, buying opens Checkout in the browser and polls the session until it's paid. On the
//! web, buying sends this tab to Checkout; when Stripe sends the buyer back, the paywall finds
//! `stripe_session` in the address, checks it with your server and records the purchase.
//! The success page alone is no proof of payment, so access comes from your server's answer.
//! See /docs/components/stripe-checkout for a server.

use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use futures::AsyncReadExt;
use gpui::{
    App, AppContext, AsyncApp, SharedString, Task,
    http_client::{AsyncBody, HttpClient, Method, Request},
};
use serde_json::{Value, json};

use crate::ui::payments::{Outcome, Product, Purchase, Store, StoreError};

/// How often desktop checks whether the buyer has paid.
const POLL: Duration = Duration::from_secs(2);
/// The address parameter Stripe brings the buyer back with, on the web.
#[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
const SESSION_PARAM: &str = "stripe_session";

/// Sells through Stripe Checkout, via your server.
#[derive(Clone)]
pub struct StripeCheckout {
    server: SharedString,
    headers: Vec<(SharedString, SharedString)>,
    products: Rc<Vec<Product>>,
    /// The last Checkout page opened, for "Reopen checkout".
    last_url: Rc<RefCell<Option<String>>>,
}

impl StripeCheckout {
    /// `server` is the base URL of your billing endpoints, without a trailing slash.
    pub fn new(server: impl Into<SharedString>) -> Self {
        Self {
            server: server.into(),
            headers: Vec::new(),
            products: Rc::new(Vec::new()),
            last_url: Rc::new(RefCell::new(None)),
        }
    }

    /// A header sent with every request, such as the signed-in user's token.
    pub fn header(mut self, name: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// What you sell: one product per Stripe price, with the price shown on the paywall.
    pub fn products(mut self, products: Vec<Product>) -> Self {
        self.products = Rc::new(products);
        self
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.server.trim_end_matches('/'))
    }

    fn request(&self, method: Method, path: &str, body: Option<Value>, cx: &App) -> Task<Result<Value, StoreError>> {
        let call = self.call(method, path, body, cx);
        cx.background_spawn(async move { call.await.map_err(|failure| failure.error) })
    }

    /// Like `request`, but keeps the HTTP status of a refusal.
    fn call(&self, method: Method, path: &str, body: Option<Value>, cx: &App) -> Task<Result<Value, Failure>> {
        let client = cx.http_client();
        let mut builder = Request::builder().method(method).uri(self.url(path));
        for (name, value) in &self.headers {
            builder = builder.header(name.as_ref(), value.as_ref());
        }
        let body = match body {
            Some(body) => {
                builder = builder.header("Content-Type", "application/json");
                AsyncBody::from(body.to_string())
            }
            None => AsyncBody::empty(),
        };
        let request = builder.body(body).map_err(|e| Failure { status: None, error: e.into() });
        cx.background_spawn(async move { send(client, request?).await })
    }
}

/// A request that failed, with the server's status when it answered.
struct Failure {
    status: Option<u16>,
    error: StoreError,
}

async fn send(client: Arc<dyn HttpClient>, request: Request<AsyncBody>) -> Result<Value, Failure> {
    let offline = |e: &dyn std::fmt::Display| {
        eprintln!("Stripe checkout: {e}");
        Failure {
            status: None,
            error: StoreError::Unavailable("Couldn't reach the payment server. Check your connection and try again.".into()),
        }
    };
    let mut response = client.send(request).await.map_err(|e| offline(&e))?;
    let mut text = String::new();
    response.body_mut().read_to_string(&mut text).await.map_err(|e| offline(&e))?;
    let status = response.status();
    if !status.is_success() {
        // Not the body: an error page can echo tokens or customer details.
        eprintln!("Stripe checkout: the server answered {status}");
        return Err(Failure {
            status: Some(status.as_u16()),
            error: StoreError::Failed("The payment server couldn't start checkout. Try again.".into()),
        });
    }
    serde_json::from_str(&text).map_err(|e| {
        eprintln!("Stripe checkout: the server's answer isn't JSON ({e})");
        Failure {
            status: Some(status.as_u16()),
            error: StoreError::Failed("The payment server sent an answer this app can't read.".into()),
        }
    })
}

impl From<gpui::http_client::http::Error> for StoreError {
    fn from(e: gpui::http_client::http::Error) -> Self {
        StoreError::Failed(format!("Bad payment server address: {e}").into())
    }
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// Whether `id` looks like a Checkout Session ID, so it's safe in a request path.
fn is_session_id(id: &str) -> bool {
    id.starts_with("cs_") && id.len() <= 255 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Reads a session as Stripe reports it: paid, still settling, expired or still open.
fn outcome(session: &Value, id: &str) -> Option<Outcome> {
    match (text(session, "status").as_str(), text(session, "payment_status").as_str()) {
        ("complete", "paid" | "no_payment_required") => Some(Outcome::Purchased(Purchase {
            product_id: text(session, "price").into(),
            transaction_id: id.to_string().into(),
        })),
        // Bank debits and some wallets settle later; the webhook grants access when they do.
        ("complete", _) => Some(Outcome::Pending),
        ("expired", _) => Some(Outcome::Cancelled),
        _ => None,
    }
}

impl Store for StripeCheckout {
    fn products(&self, ids: &[SharedString], _cx: &mut App) -> Task<Result<Vec<Product>, StoreError>> {
        let products: Vec<Product> =
            ids.iter().filter_map(|id| self.products.iter().find(|p| p.id == *id).cloned()).collect();
        Task::ready(Ok(products))
    }

    /// Back from Checkout on the web: asks the server about the session Stripe named. The address
    /// keeps the session until the answer is final (paid or expired), so a payment still settling,
    /// or a check that couldn't reach the server, is checked again on the next load instead of
    /// leaving the buyer on "Continue to checkout" with money on the way.
    fn resume(&self, cx: &mut App) -> Task<Option<Result<Outcome, StoreError>>> {
        let Some(session) = web::returned_session() else { return Task::ready(None) };
        let check = self.call(Method::GET, &format!("/checkout/{session}"), None, cx);
        cx.spawn(async move |_| {
            let answer = match check.await {
                Ok(answer) => answer,
                // Not this buyer's session, or no such session: a stale or shared link. Drop it so
                // it can't block buying.
                Err(Failure { status: Some(403 | 404 | 410), .. }) => {
                    web::forget_session();
                    return None;
                }
                Err(_) => {
                    return Some(Err(StoreError::Failed(
                        "Couldn't confirm your payment yet. Reload this page to check again.".into(),
                    )));
                }
            };
            let outcome = outcome(&answer, &session)?;
            if matches!(outcome, Outcome::Purchased(_) | Outcome::Cancelled) {
                web::forget_session();
            }
            Some(Ok(outcome))
        })
    }

    fn purchase(&self, product: &Product, cx: &mut App) -> Task<Result<Outcome, StoreError>> {
        let body = json!({ "price": product.id.as_ref(), "return_url": web::here() });
        let create = self.request(Method::POST, "/checkout", Some(body), cx);
        let this = self.clone();
        cx.spawn(async move |cx: &mut AsyncApp| {
            let session = create.await?;
            let (id, url) = (text(&session, "id"), text(&session, "url"));
            if !is_session_id(&id) || url.is_empty() {
                return Err(StoreError::Failed("The payment server didn't send a checkout page.".into()));
            }
            *this.last_url.borrow_mut() = Some(url.clone());
            if web::go(&url) {
                // This tab is leaving for Checkout; the purchase finishes when it comes back.
                std::future::pending::<()>().await;
            }
            cx.update(|cx| cx.open_url(&url));
            loop {
                cx.background_executor().timer(POLL).await;
                let check = cx.update(|cx| this.request(Method::GET, &format!("/checkout/{id}"), None, cx));
                // A dropped connection shouldn't end the wait; the buyer may still be paying.
                if let Ok(answer) = check.await
                    && let Some(outcome) = outcome(&answer, &id)
                {
                    return Ok(outcome);
                }
            }
        })
    }

    fn restore(&self, cx: &mut App) -> Task<Result<Vec<Purchase>, StoreError>> {
        let owned = self.request(Method::GET, "/purchases", None, cx);
        cx.background_spawn(async move {
            let answer = owned.await?;
            Ok(answer
                .get("purchases")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|p| Purchase { product_id: text(p, "price").into(), transaction_id: text(p, "id").into() })
                .filter(|p| !p.product_id.is_empty())
                .collect())
        })
    }

    fn in_browser(&self) -> bool {
        true
    }

    fn reopen(&self, cx: &mut App) {
        if let Some(url) = self.last_url.borrow().clone() {
            cx.open_url(&url);
        }
    }

    fn manage(&self, cx: &mut App) {
        let portal = self.request(Method::POST, "/portal", Some(json!({ "return_url": web::here() })), cx);
        cx.spawn(async move |cx: &mut AsyncApp| {
            match portal.await {
                Ok(answer) => {
                    let url = text(&answer, "url");
                    if !url.is_empty() && !web::go(&url) {
                        cx.update(|cx| cx.open_url(&url));
                    }
                }
                Err(e) => eprintln!("Stripe portal: {e}"),
            }
        })
        .detach();
    }

    fn name(&self) -> &'static str {
        "Stripe"
    }
}

/// The browser's address bar, on the web; nothing elsewhere.
#[cfg(target_family = "wasm")]
mod web {
    use js_sys::{
        Function, Reflect,
        wasm_bindgen::{JsCast, JsValue},
    };

    use super::SESSION_PARAM;

    fn get(target: &JsValue, key: &str) -> Option<JsValue> {
        Reflect::get(target, &JsValue::from_str(key)).ok().filter(|v| !v.is_undefined() && !v.is_null())
    }

    fn call(target: &JsValue, method: &str, args: &[JsValue]) -> bool {
        let Some(f) = get(target, method).and_then(|f| f.dyn_into::<Function>().ok()) else { return false };
        let args: js_sys::Array = args.iter().collect();
        f.apply(target, &args).is_ok()
    }

    fn location() -> Option<JsValue> {
        get(&js_sys::global(), "location")
    }

    /// This page's address, for Stripe to send the buyer back to.
    pub fn here() -> Option<String> {
        location().and_then(|l| get(&l, "href")).and_then(|h| h.as_string())
    }

    /// Sends this tab to `url`.
    pub fn go(url: &str) -> bool {
        location().is_some_and(|l| call(&l, "assign", &[JsValue::from_str(url)]))
    }

    /// The address split at its query: what comes before, and each `key=value` pair after.
    fn split(href: &str) -> (&str, Vec<&str>, &str) {
        let (rest, hash) = href.split_once('#').map_or((href, ""), |(r, h)| (r, h));
        let (base, query) = rest.split_once('?').unwrap_or((rest, ""));
        (base, query.split('&').filter(|p| !p.is_empty()).collect(), hash)
    }

    /// The Checkout Session Stripe sent the buyer back with, if any. Session IDs are URL-safe.
    pub fn returned_session() -> Option<String> {
        let href = here()?;
        let (_, params, _) = split(&href);
        params
            .iter()
            .find_map(|p| p.strip_prefix(SESSION_PARAM)?.strip_prefix('='))
            .filter(|s| super::is_session_id(s))
            .map(str::to_string)
    }

    /// Takes the session out of the address, so reloading the page doesn't check it again.
    pub fn forget_session() {
        let Some(href) = here() else { return };
        let (base, params, hash) = split(&href);
        let kept: Vec<&str> =
            params.into_iter().filter(|p| p.split('=').next() != Some(SESSION_PARAM)).collect();
        let mut clean = base.to_string();
        if !kept.is_empty() {
            clean = format!("{clean}?{}", kept.join("&"));
        }
        if !hash.is_empty() {
            clean = format!("{clean}#{hash}");
        }
        if let Some(history) = get(&js_sys::global(), "history") {
            call(&history, "replaceState", &[JsValue::NULL, JsValue::from_str(""), JsValue::from_str(&clean)]);
        }
    }
}

#[cfg(not(target_family = "wasm"))]
mod web {
    pub fn here() -> Option<String> {
        None
    }

    pub fn go(_url: &str) -> bool {
        false
    }

    pub fn returned_session() -> Option<String> {
        None
    }

    pub fn forget_session() {}
}
