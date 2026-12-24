//! Native tests for registry/ui/payments.rs. They live here rather than in payments.rs, which users
//! copy into crates without gpui's test-support. Run them on macOS with:
//!
//! ```sh
//! cargo test --features gpui_platform/runtime_shaders,gpui/test-support
//! ```

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{App, AppContext as _, Entity, SharedString, Task, TestAppContext};

use crate::ui::payments::{self, Outcome, Product, Purchase, PurchaseFlow, Status, Store, StoreError};

/// A store that can't be reached for its first few lookups, then answers that the buyer owns
/// pro.yearly. Like Play on a phone that takes a while to connect after launch.
#[derive(Clone, Default)]
struct FlakyStore {
    product_failures: Rc<Cell<u32>>,
    owned_failures: Rc<Cell<u32>>,
    owned_calls: Rc<Cell<u32>>,
}

impl FlakyStore {
    fn new(product_failures: u32, owned_failures: u32) -> Self {
        let store = Self::default();
        store.product_failures.set(product_failures);
        store.owned_failures.set(owned_failures);
        store
    }
}

fn unreachable() -> StoreError {
    StoreError::Unavailable("Couldn't reach the store.".into())
}

fn fail_once(failures: &Cell<u32>) -> bool {
    let left = failures.get();
    failures.set(left.saturating_sub(1));
    left > 0
}

impl Store for FlakyStore {
    fn products(&self, ids: &[SharedString], _: &mut App) -> Task<Result<Vec<Product>, StoreError>> {
        if fail_once(&self.product_failures) {
            return Task::ready(Err(unreachable()));
        }
        Task::ready(Ok(ids
            .iter()
            .map(|id| Product::new(id.clone(), "Inbox Pro", 29_990_000, "USD"))
            .collect()))
    }

    fn purchase(&self, _: &Product, _: &mut App) -> Task<Result<Outcome, StoreError>> {
        Task::ready(Err(unreachable()))
    }

    fn restore(&self, _: &mut App) -> Task<Result<Vec<Purchase>, StoreError>> {
        self.owned_calls.set(self.owned_calls.get() + 1);
        if fail_once(&self.owned_failures) {
            return Task::ready(Err(unreachable()));
        }
        Task::ready(Ok(vec![Purchase {
            product_id: "pro.yearly".into(),
            transaction_id: "t1".into(),
        }]))
    }
}

fn status(flow: &Entity<PurchaseFlow>, cx: &mut TestAppContext) -> Status {
    flow.read_with(cx, |flow, _| flow.status().clone())
}

/// Opens the paywall right away, while the launch check is still running.
fn launch(store: &FlakyStore, cx: &mut TestAppContext) -> Entity<PurchaseFlow> {
    cx.update(|cx| payments::init(store.clone(), cx));
    let flow = cx.new(|cx| PurchaseFlow::new(["pro.yearly", "pro.monthly"], cx));
    cx.run_until_parked();
    flow
}

fn wait(seconds: u64, cx: &mut TestAppContext) {
    cx.executor().advance_clock(Duration::from_secs(seconds));
    cx.run_until_parked();
}

#[gpui::test]
fn a_failed_launch_check_tries_again_by_itself(cx: &mut TestAppContext) {
    let store = FlakyStore::new(0, 1);
    let flow = launch(&store, cx);
    // The plans loaded but ownership isn't known yet.
    assert_eq!(status(&flow, cx), Status::Ready);
    assert_eq!(store.owned_calls.get(), 1);

    wait(2, cx);
    assert_eq!(store.owned_calls.get(), 2);
    assert_eq!(status(&flow, cx), Status::Purchased);
    assert!(!flow.read_with(cx, |flow, _| flow.can_buy()));
}

#[gpui::test]
fn try_again_rechecks_once_the_retries_run_out(cx: &mut TestAppContext) {
    let store = FlakyStore::new(1, 3);
    let flow = launch(&store, cx);
    wait(2, cx);
    wait(8, cx);
    assert_eq!(store.owned_calls.get(), 3);
    assert!(matches!(status(&flow, cx), Status::Unavailable(_)));

    // No more tries on its own.
    wait(60, cx);
    assert_eq!(store.owned_calls.get(), 3);

    // Try again.
    flow.update(cx, |flow, cx| flow.load(cx));
    cx.run_until_parked();
    assert_eq!(store.owned_calls.get(), 4);
    assert_eq!(status(&flow, cx), Status::Purchased);
}

#[gpui::test]
fn a_launch_check_that_worked_isnt_repeated(cx: &mut TestAppContext) {
    let store = FlakyStore::new(1, 0);
    let flow = launch(&store, cx);
    flow.update(cx, |flow, cx| flow.load(cx));
    cx.run_until_parked();
    wait(60, cx);
    assert_eq!(store.owned_calls.get(), 1);
    assert_eq!(status(&flow, cx), Status::Purchased);
}
