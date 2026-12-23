//! StoreKit 2 behind `crate::ui::payments::Store`, so the iOS paywall sells real subscriptions
//! through the App Store. Install it once at startup:
//!
//! ```ignore
//! crate::ui::payments::init(crate::ios::storekit::AppStore::new(), cx);
//! ```
//!
//! StoreKit 2 is Swift-only, so the store calls a small Swift file, `HyuskuiStoreKit.swift`, that
//! your build.rs compiles with swiftc and links. Rust starts each request and polls for the answer
//! on GPUI's thread; StoreKit never calls into Rust. See /docs/ios/storekit for the Swift file and
//! the build.rs lines.
//!
//! Purchases are verified on the device (StoreKit checks Apple's signature) and finished. A server
//! that grants access should still check the transaction with the App Store Server API.
#![cfg(target_os = "ios")]

use std::{
    ffi::{CStr, CString, c_char},
    time::Duration,
};

use gpui::{App, AsyncApp, SharedString, Task};

use crate::ui::payments::{Outcome, Period, Product, Purchase, Store, StoreError};

unsafe extern "C" {
    fn hyuskui_storekit_products(ids: *const c_char) -> i32;
    fn hyuskui_storekit_purchase(product_id: *const c_char) -> i32;
    fn hyuskui_storekit_restore(sync: bool) -> i32;
    fn hyuskui_storekit_manage();
    fn hyuskui_storekit_take(id: i32) -> *mut c_char;
    fn hyuskui_storekit_free(text: *mut c_char);
}

const POLL: Duration = Duration::from_millis(50);

/// Sells through the App Store. Products are the IDs set up in App Store Connect, or in a
/// StoreKit configuration file while testing in Xcode.
#[derive(Clone, Copy, Default)]
pub struct AppStore;

impl AppStore {
    pub fn new() -> Self {
        Self
    }
}

impl Store for AppStore {
    fn products(&self, ids: &[SharedString], cx: &mut App) -> Task<Result<Vec<Product>, StoreError>> {
        let order: Vec<SharedString> = ids.to_vec();
        let joined = c_string(&ids.iter().map(|id| id.as_ref()).collect::<Vec<_>>().join("\n"));
        let request = unsafe { hyuskui_storekit_products(joined.as_ptr()) };
        cx.spawn(async move |cx: &mut AsyncApp| {
            let (_, rows) = answer(request, cx).await?;
            let mut products: Vec<Product> = rows.iter().filter_map(|row| product(row)).collect();
            // StoreKit returns products in no particular order; keep the order the app asked for.
            products.sort_by_key(|p| order.iter().position(|id| *id == p.id).unwrap_or(usize::MAX));
            Ok(products)
        })
    }

    fn purchase(&self, product: &Product, cx: &mut App) -> Task<Result<Outcome, StoreError>> {
        let id = c_string(&product.id);
        let request = unsafe { hyuskui_storekit_purchase(id.as_ptr()) };
        cx.spawn(async move |cx: &mut AsyncApp| {
            let (status, rows) = answer(request, cx).await?;
            match status.as_str() {
                "cancelled" => Ok(Outcome::Cancelled),
                "pending" => Ok(Outcome::Pending),
                "purchased" => rows
                    .first()
                    .and_then(|row| purchase(row))
                    .map(Outcome::Purchased)
                    .ok_or_else(|| StoreError::Failed("The App Store didn't say what was bought.".into())),
                _ => Err(StoreError::Failed("The App Store sent an answer this app can't read.".into())),
            }
        })
    }

    fn restore(&self, cx: &mut App) -> Task<Result<Vec<Purchase>, StoreError>> {
        // Restore runs on a tap of Restore Purchases, the one time Apple wants AppStore.sync().
        entitlements(true, cx)
    }

    fn owned(&self, cx: &mut App) -> Task<Result<Vec<Purchase>, StoreError>> {
        // At launch: what this device already knows, with no sign-in sheet. This also starts
        // listening for renewals and Ask to Buy approvals.
        entitlements(false, cx)
    }

    fn manage(&self, _cx: &mut App) {
        unsafe { hyuskui_storekit_manage() }
    }

    fn name(&self) -> &'static str {
        "the App Store"
    }
}

fn entitlements(sync: bool, cx: &mut App) -> Task<Result<Vec<Purchase>, StoreError>> {
    let request = unsafe { hyuskui_storekit_restore(sync) };
    cx.spawn(async move |cx: &mut AsyncApp| {
        let (status, rows) = answer(request, cx).await?;
        if status == "cancelled" {
            return Ok(Vec::new());
        }
        Ok(rows.iter().filter_map(|row| purchase(row)).collect())
    })
}

fn c_string(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}

/// Waits for request `id`'s answer: its status line and its records, each split on tabs.
async fn answer(id: i32, cx: &mut AsyncApp) -> Result<(String, Vec<Vec<String>>), StoreError> {
    loop {
        let text = unsafe { hyuskui_storekit_take(id) };
        if !text.is_null() {
            let owned = unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned();
            unsafe { hyuskui_storekit_free(text) };
            let mut lines = owned.lines();
            let status = lines.next().unwrap_or_default().to_string();
            let rows: Vec<Vec<String>> = lines
                .filter(|l| !l.is_empty())
                .map(|l| l.split('\t').map(str::to_string).collect())
                .collect();
            if status == "error" {
                let row = rows.first();
                let kind = row.and_then(|r| r.first()).map(String::as_str).unwrap_or("failed");
                let detail = row.and_then(|r| r.get(1)).cloned().unwrap_or_default();
                eprintln!("StoreKit answered {kind}: {detail}");
                return Err(match kind {
                    "unavailable" => StoreError::Unavailable(detail.into()),
                    "unverified" => StoreError::Failed(
                        "The App Store couldn't confirm this purchase. Tap Restore Purchases to try again.".into(),
                    ),
                    _ => StoreError::Failed(if detail.is_empty() {
                        "The App Store couldn't finish the purchase. Try again.".into()
                    } else {
                        detail.into()
                    }),
                });
            }
            return Ok((status, rows));
        }
        cx.background_executor().timer(POLL).await;
    }
}

/// id, title, formatted price, micros, currency, ISO 8601 period, offer token (unused on iOS).
fn product(row: &[String]) -> Option<Product> {
    let [id, title, price, micros, currency, period, _] = row else { return None };
    let mut product = Product::new(id.clone(), title.clone(), micros.parse().ok()?, currency.clone());
    // The App Store formats the price for the buyer's storefront; keep its text over ours.
    product.price = price.clone().into();
    product.period = match period.as_str() {
        "P1W" | "P7D" => Some(Period::Week),
        "P1M" => Some(Period::Month),
        "P1Y" | "P12M" => Some(Period::Year),
        _ => None,
    };
    Some(product)
}

fn purchase(row: &[String]) -> Option<Purchase> {
    let [product_id, transaction_id] = row else { return None };
    Some(Purchase { product_id: product_id.clone().into(), transaction_id: transaction_id.clone().into() })
}
