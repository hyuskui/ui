//! Payments: one purchase API over in-app purchases (StoreKit on iOS, Google Play Billing on
//! Android) and Stripe Checkout (desktop and the web), with a demo store that answers like a real
//! one so screens can be built and previewed before any product exists.
//!
//! Install a store once at startup with [`init`]. The paywall and checkout screens drive a
//! [`PurchaseFlow`], which loads the products, buys the selected one and restores earlier
//! purchases. Until a store is installed, every purchase fails as unavailable: nothing is ever
//! granted by default. Install a [`DemoStore`] explicitly for previews and emulators.
//!
//! Stores report purchases that arrive outside a [`Store::purchase`] call (renewals, Ask to Buy
//! approvals, a pending payment that went through) with [`record`], so [`owns`] stays current.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    fmt,
    rc::Rc,
    time::Duration,
};

use gpui::{App, Context, Global, SharedString, Subscription, Task};

/// How often a subscription renews.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Week,
    Month,
    Year,
}

impl Period {
    /// "week", "month" or "year".
    pub fn noun(self) -> &'static str {
        match self {
            Period::Week => "week",
            Period::Month => "month",
            Period::Year => "year",
        }
    }

    /// "Weekly", "Monthly" or "Yearly".
    pub fn adjective(self) -> &'static str {
        match self {
            Period::Week => "Weekly",
            Period::Month => "Monthly",
            Period::Year => "Yearly",
        }
    }

    fn months(self) -> f64 {
        match self {
            Period::Week => 12.0 / 52.0,
            Period::Month => 1.0,
            Period::Year => 12.0,
        }
    }
}

/// Something to sell: a subscription when it has a [`Period`], otherwise a one-time purchase.
#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    /// The product ID set up in App Store Connect, the Play Console or Stripe (a price ID).
    pub id: SharedString,
    pub title: SharedString,
    /// The price as the store formats it for the buyer, such as "$29.99" or "29,99 €".
    pub price: SharedString,
    /// The price in millionths of the currency unit, as StoreKit and Play report it.
    pub price_micros: i64,
    /// ISO 4217, such as "USD".
    pub currency: SharedString,
    pub period: Option<Period>,
    /// Google Play's token for the base plan or offer to buy. Play Billing fills it in.
    pub offer_token: Option<SharedString>,
}

impl Product {
    /// A one-time product priced in `currency`. Add [`Product::period`] for a subscription.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        price_micros: i64,
        currency: impl Into<SharedString>,
    ) -> Self {
        let currency = currency.into();
        Self {
            id: id.into(),
            title: title.into(),
            price: format_price(price_micros, &currency),
            price_micros,
            currency,
            period: None,
            offer_token: None,
        }
    }

    pub fn period(mut self, period: Period) -> Self {
        self.period = Some(period);
        self
    }

    /// The price with its period, such as "$29.99 a year", or the bare price for a one-time product.
    pub fn price_per_period(&self) -> SharedString {
        match self.period {
            Some(period) => format!("{} a {}", self.price, period.noun()).into(),
            None => self.price.clone(),
        }
    }

    /// What a yearly or weekly plan comes to each month, such as "$2.50 a month".
    pub fn monthly_price(&self) -> Option<SharedString> {
        let period = self.period.filter(|period| *period != Period::Month)?;
        let micros = (self.price_micros as f64 / period.months()).round() as i64;
        Some(format!("{} a month", format_price(micros, &self.currency)).into())
    }

    fn monthly_micros(&self) -> Option<f64> {
        Some(self.price_micros as f64 / self.period?.months())
    }
}

/// Formats an amount for display: "$29.99", "€4.99", "¥480", or "CHF 9.00" for currencies
/// without a symbol here. Prefer the store's own [`Product::price`], which follows the buyer's
/// locale; this is for amounts the store doesn't format, such as a monthly equivalent.
pub fn format_price(micros: i64, currency: &str) -> SharedString {
    let (symbol, decimals) = match currency {
        "USD" | "CAD" | "AUD" | "NZD" | "SGD" | "HKD" | "MXN" => ("$", 2),
        "EUR" => ("€", 2),
        "GBP" => ("£", 2),
        "INR" => ("₹", 2),
        "JPY" => ("¥", 0),
        "KRW" => ("₩", 0),
        _ => ("", 2),
    };
    let scale = 10_i64.pow(6 - decimals);
    let units = (micros + scale / 2) / scale;
    let amount = if decimals == 0 {
        thousands(units)
    } else {
        format!("{}.{:02}", thousands(units / 100), units % 100)
    };
    if symbol.is_empty() {
        format!("{currency} {amount}").into()
    } else {
        format!("{symbol}{amount}").into()
    }
}

/// `n` with commas between thousands, such as "3,333", as the stores show prices.
fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if n < 0 {
        grouped.push('-');
    }
    for (ix, digit) in digits.chars().enumerate() {
        if ix > 0 && (digits.len() - ix) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// How much less `product` costs per month than the dearest subscription in `products`, in whole
/// percent, such as 50 for a yearly plan at half the monthly price. None when it saves nothing.
pub fn saving(product: &Product, products: &[Product]) -> Option<u32> {
    let own = product.monthly_micros()?;
    let dearest = products
        .iter()
        .filter(|other| other.currency == product.currency)
        .filter_map(Product::monthly_micros)
        .fold(0.0_f64, f64::max);
    let percent = ((1.0 - own / dearest) * 100.0).round();
    (dearest > 0.0 && percent >= 1.0).then_some(percent as u32)
}

/// A completed purchase.
#[derive(Clone, Debug, PartialEq)]
pub struct Purchase {
    pub product_id: SharedString,
    /// The store's transaction ID, or the Stripe Checkout session ID.
    pub transaction_id: SharedString,
}

/// How a purchase ended. A buyer backing out is [`Outcome::Cancelled`], not an error.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Purchased(Purchase),
    /// Waiting on someone else: Ask to Buy, or a payment method that settles later. The store
    /// calls [`record`] if it goes through.
    Pending,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoreError {
    /// The store can't sell right now: no store account, billing turned off, products not set up.
    Unavailable(SharedString),
    /// The purchase or lookup went wrong, such as a declined card or a network error.
    Failed(SharedString),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Unavailable(message) | StoreError::Failed(message) => f.write_str(message),
        }
    }
}

/// A place to buy things: StoreKit, Google Play Billing, Stripe Checkout or the demo store.
/// Methods run on the main thread and return tasks that finish there.
pub trait Store: 'static {
    /// The products with these IDs, in the same order, skipping any the store doesn't know.
    fn products(&self, ids: &[SharedString], cx: &mut App) -> Task<Result<Vec<Product>, StoreError>>;

    /// Buys `product`, showing the store's own purchase sheet or payment page.
    fn purchase(&self, product: &Product, cx: &mut App) -> Task<Result<Outcome, StoreError>>;

    /// Everything the signed-in buyer owns now: active subscriptions and one-time purchases. Runs
    /// when the buyer taps Restore, so a store may ask them to sign in.
    fn restore(&self, cx: &mut App) -> Task<Result<Vec<Purchase>, StoreError>>;

    /// What the buyer owns, checked quietly at launch by [`init`]: no sign-in sheet, nothing the
    /// buyer has to tap. Stores also finish any purchase left half done here, such as one Play
    /// hasn't had acknowledged. Defaults to [`Store::restore`].
    fn owned(&self, cx: &mut App) -> Task<Result<Vec<Purchase>, StoreError>> {
        self.restore(cx)
    }

    /// A purchase that finished away from the app, such as Stripe sending the buyer back to this
    /// page. [`PurchaseFlow`] asks once it has loaded.
    fn resume(&self, _cx: &mut App) -> Task<Option<Result<Outcome, StoreError>>> {
        Task::ready(None)
    }

    /// Whether [`Store::purchase`] finishes in a browser (Stripe Checkout) rather than a sheet over
    /// the app, so screens show "finish paying in your browser" while it runs.
    fn in_browser(&self) -> bool {
        false
    }

    /// Opens the payment page again, for a buyer who closed the tab.
    fn reopen(&self, _cx: &mut App) {}

    /// Opens the store's page for managing and canceling subscriptions.
    fn manage(&self, _cx: &mut App) {}

    /// The name buyers know the store by, for messages: "the App Store", "Google Play", "Stripe".
    fn name(&self) -> &'static str {
        "the store"
    }
}

struct Payments {
    store: Rc<dyn Store>,
    owned: BTreeSet<SharedString>,
    check: Check,
}

/// Where the quiet ownership check ([`Store::owned`]) stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Running,
    Done,
    Failed,
}

impl Global for Payments {}

/// Installs the store the app sells through, such as `PlayStore`, `AppStore` or `StripeCheckout`,
/// then asks it quietly what the buyer already owns ([`Store::owned`]), so a subscriber opens the
/// app subscribed. Starts with nothing owned, so purchases recorded through an earlier store (such
/// as a demo store) don't carry over.
pub fn init(store: impl Store, cx: &mut App) {
    let store: Rc<dyn Store> = Rc::new(store);
    cx.set_global(Payments { store, owned: BTreeSet::new(), check: Check::Running });
    check_owned(cx);
}

/// How long to wait before asking again when the launch check fails. Play can take half a minute
/// to connect just after launch and then answer straight away.
const CHECK_RETRIES: [Duration; 2] = [Duration::from_secs(2), Duration::from_secs(8)];

/// Asks the installed store quietly what the buyer owns and records it, trying again a couple of
/// times if the store can't be reached. [`PurchaseFlow::load`] asks again if every try failed, so
/// an owner who taps Try again isn't shown plans.
fn check_owned(cx: &mut App) {
    let store = store(cx);
    cx.global_mut::<Payments>().check = Check::Running;
    let installed = move |cx: &App| cx.try_global::<Payments>().is_some_and(|p| Rc::ptr_eq(&p.store, &store));
    cx.spawn(async move |cx| {
        let mut retries = CHECK_RETRIES.into_iter();
        loop {
            // Only while this store is still the installed one.
            let Some(owned) = cx.update(|cx| installed(cx).then(|| payments_store(cx).owned(cx))) else {
                return;
            };
            let result = owned.await;
            let retry = cx.update(|cx| {
                if !installed(cx) {
                    return None;
                }
                match result {
                    Ok(purchases) => {
                        for purchase in &purchases {
                            record(purchase, cx);
                        }
                        cx.global_mut::<Payments>().check = Check::Done;
                        None
                    }
                    Err(error) => {
                        eprintln!("payments: couldn't check what the buyer owns: {error}");
                        let retry = retries.next();
                        let payments = cx.global_mut::<Payments>();
                        if retry.is_none() && payments.check != Check::Done {
                            payments.check = Check::Failed;
                        }
                        retry
                    }
                }
            });
            let Some(delay) = retry else { return };
            cx.background_executor().timer(delay).await;
        }
    })
    .detach();
}

fn payments_store(cx: &App) -> Rc<dyn Store> {
    cx.global::<Payments>().store.clone()
}

/// The installed store. Without one, a store that refuses every request as unavailable, so a
/// missing [`init`] can never unlock anything.
pub fn store(cx: &mut App) -> Rc<dyn Store> {
    if !cx.has_global::<Payments>() {
        cx.set_global(Payments { store: Rc::new(NoStore), owned: BTreeSet::new(), check: Check::Done });
    }
    cx.global::<Payments>().store.clone()
}

/// What [`store`] hands out before [`init`]: it sells nothing.
struct NoStore;

impl NoStore {
    fn refuse<T: 'static>() -> Task<Result<T, StoreError>> {
        Task::ready(Err(StoreError::Unavailable("No store is set up in this app.".into())))
    }
}

impl Store for NoStore {
    fn products(&self, _: &[SharedString], _: &mut App) -> Task<Result<Vec<Product>, StoreError>> {
        Self::refuse()
    }

    fn purchase(&self, _: &Product, _: &mut App) -> Task<Result<Outcome, StoreError>> {
        Self::refuse()
    }

    fn restore(&self, _: &mut App) -> Task<Result<Vec<Purchase>, StoreError>> {
        Self::refuse()
    }
}

/// Whether the buyer owns `product_id`, as of the last purchase, restore or [`record`].
pub fn owns(product_id: &str, cx: &App) -> bool {
    cx.try_global::<Payments>().is_some_and(|payments| payments.owned.contains(product_id))
}

/// Notes a purchase, including ones that arrive outside [`Store::purchase`]: renewals, Ask to Buy
/// approvals and pending payments that went through. Redraws open windows.
pub fn record(purchase: &Purchase, cx: &mut App) {
    store(cx);
    cx.global_mut::<Payments>().owned.insert(purchase.product_id.clone());
    cx.refresh_windows();
}

/// Forgets a purchase, such as a subscription that lapsed or was refunded.
pub fn revoke(product_id: &str, cx: &mut App) {
    if cx.has_global::<Payments>() {
        cx.global_mut::<Payments>().owned.remove(product_id);
        cx.refresh_windows();
    }
}

/// Where a [`PurchaseFlow`] is.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Loading,
    Ready,
    /// The store can't sell right now; [`PurchaseFlow::load`] tries again.
    Unavailable(SharedString),
    /// The store's purchase sheet is up.
    Purchasing,
    /// The payment page is open in the browser (Stripe Checkout).
    Waiting,
    /// Waiting on Ask to Buy or a payment that settles later.
    Pending,
    Purchased,
    Restoring,
    /// A restore found something the buyer owns.
    Restored,
    /// A restore found nothing.
    NothingToRestore,
    Failed(SharedString),
}

/// Loads a set of products from a [`Store`], keeps track of the one picked, and buys or restores.
/// Paywall and checkout screens render from it.
pub struct PurchaseFlow {
    store: Rc<dyn Store>,
    ids: Vec<SharedString>,
    products: Vec<Product>,
    selected: usize,
    status: Status,
    task: Option<Task<()>>,
    /// A purchase finished away from the app that couldn't be confirmed yet; buying again could
    /// charge twice.
    unconfirmed: bool,
    _owned: Option<Subscription>,
}

impl PurchaseFlow {
    /// A flow over the installed store (see [`init`]) that loads `ids` straight away.
    pub fn new(ids: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) -> Self {
        let store = store(cx);
        Self::with_store(store, ids, cx)
    }

    /// A flow over a particular store, such as a [`DemoStore`] in a preview.
    pub fn with_store(
        store: Rc<dyn Store>,
        ids: impl IntoIterator<Item = impl Into<SharedString>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut flow = Self {
            store,
            ids: ids.into_iter().map(Into::into).collect(),
            products: Vec::new(),
            selected: 0,
            status: Status::Loading,
            task: None,
            unconfirmed: false,
            _owned: None,
        };
        // The launch check ([`init`]) can answer after the plans load; ownership wins over any
        // state that isn't mid-purchase. Renewals and approvals made while the app is closed show
        // up in the next launch check.
        flow._owned = Some(cx.observe_global::<Payments>(|this, cx| {
            let settled = matches!(this.status, Status::Ready | Status::Pending | Status::Failed(_));
            if settled && this.products.iter().any(|product| owns(&product.id, cx)) {
                this.status = Status::Purchased;
                this.unconfirmed = false;
                cx.notify();
            }
        }));
        flow.load(cx);
        flow
    }

    /// Fetches the products again, such as after [`Status::Unavailable`], and asks again what the
    /// buyer owns if the launch check failed. Also finishes a purchase the store completed away from
    /// the app ([`Store::resume`]), such as a Stripe Checkout this page was sent back from, so the
    /// flow stays [`Status::Loading`] until it knows whether the buyer paid.
    pub fn load(&mut self, cx: &mut Context<Self>) {
        self.status = Status::Loading;
        let check_failed = cx
            .try_global::<Payments>()
            .is_some_and(|p| Rc::ptr_eq(&p.store, &self.store) && p.check == Check::Failed);
        if check_failed {
            check_owned(cx);
        }
        let products = self.store.products(&self.ids, cx);
        self.task = Some(cx.spawn(async move |this, cx| {
            let products = products.await;
            let Ok(resume) = this.update(cx, |this, cx| this.store.resume(cx)) else { return };
            let resumed = resume.await;
            this.update(cx, |this, cx| {
                this.finish_load(products, resumed, cx);
                this.task = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn finish_load(
        &mut self,
        products: Result<Vec<Product>, StoreError>,
        resumed: Option<Result<Outcome, StoreError>>,
        cx: &mut Context<Self>,
    ) {
        let products = match products {
            Ok(products) if products.is_empty() => {
                eprintln!(
                    "payments: {} knows none of {:?}; check the product IDs where you set them up",
                    self.store.name(),
                    self.ids
                );
                self.status = Status::Unavailable("Try again later.".into());
                return;
            }
            Ok(products) => products,
            Err(error) => {
                self.status = Status::Unavailable(error.to_string().into());
                return;
            }
        };
        // Start on the plan that saves the most, as paywalls usually do.
        self.selected =
            (0..products.len()).max_by_key(|&ix| saving(&products[ix], &products).unwrap_or(0)).unwrap_or(0);
        self.products = products;
        self.unconfirmed = false;
        self.status = match resumed {
            Some(Ok(Outcome::Purchased(purchase))) => {
                record(&purchase, cx);
                Status::Purchased
            }
            Some(Ok(Outcome::Pending)) => Status::Pending,
            Some(Err(error)) => {
                self.unconfirmed = true;
                Status::Failed(error.to_string().into())
            }
            None | Some(Ok(Outcome::Cancelled)) => Status::Ready,
        };
        // Owning a plan already beats anything the return said.
        if self.products.iter().any(|product| owns(&product.id, cx)) {
            self.status = Status::Purchased;
            self.unconfirmed = false;
        }
    }

    pub fn products(&self) -> &[Product] {
        &self.products
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn selected(&self) -> Option<&Product> {
        self.products.get(self.selected)
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    /// The store's name for messages, such as "Google Play".
    pub fn store_name(&self) -> &'static str {
        self.store.name()
    }

    /// Whether a purchase or restore is running, so buttons should wait.
    pub fn busy(&self) -> bool {
        matches!(self.status, Status::Loading | Status::Purchasing | Status::Waiting | Status::Restoring)
    }

    /// Whether Buy should be offered: a plan is chosen, nothing is running, the buyer doesn't own a
    /// plan here already, and no earlier payment is still settling or waiting to be confirmed. Any of
    /// those could charge twice.
    pub fn can_buy(&self) -> bool {
        self.selected().is_some()
            && !self.busy()
            && !self.owned()
            && self.status != Status::Pending
            && !self.unconfirmed
    }

    /// Whether the buyer owns any of the flow's products.
    pub fn owned(&self) -> bool {
        matches!(self.status, Status::Purchased | Status::Restored)
    }

    pub fn select(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix < self.products.len() && !self.busy() {
            self.selected = ix;
            if matches!(self.status, Status::Failed(_) | Status::NothingToRestore) && !self.unconfirmed {
                self.status = Status::Ready;
            }
            cx.notify();
        }
    }

    /// Buys the selected product.
    pub fn buy(&mut self, cx: &mut Context<Self>) {
        if !self.can_buy() {
            return;
        }
        let Some(product) = self.selected().cloned() else { return };
        self.status = if self.store.in_browser() { Status::Waiting } else { Status::Purchasing };
        let task = self.store.purchase(&product, cx);
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.status = match result {
                    Ok(Outcome::Purchased(purchase)) => {
                        record(&purchase, cx);
                        Status::Purchased
                    }
                    Ok(Outcome::Pending) => Status::Pending,
                    Ok(Outcome::Cancelled) => Status::Ready,
                    Err(error) => Status::Failed(error.to_string().into()),
                };
                this.task = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Asks the store for everything the buyer already owns.
    pub fn restore(&mut self, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.status = Status::Restoring;
        let task = self.store.restore(cx);
        let ids = self.ids.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.status = match result {
                    Ok(purchases) => {
                        for purchase in &purchases {
                            record(purchase, cx);
                        }
                        if purchases.iter().any(|purchase| ids.contains(&purchase.product_id)) {
                            this.unconfirmed = false;
                            Status::Restored
                        } else {
                            Status::NothingToRestore
                        }
                    }
                    Err(error) => Status::Failed(error.to_string().into()),
                };
                this.task = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Stops waiting on a browser checkout. The payment page stays open, but the app no longer waits.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if matches!(self.status, Status::Waiting | Status::Purchasing) {
            self.task = None;
            self.status = Status::Ready;
            cx.notify();
        }
    }

    /// Opens the payment page again.
    pub fn reopen(&mut self, cx: &mut Context<Self>) {
        self.store.reopen(cx);
    }

    /// Opens the store's subscription management page.
    pub fn manage(&mut self, cx: &mut Context<Self>) {
        self.store.manage(cx);
    }
}

/// What the [`DemoStore`] does when asked to buy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DemoAnswer {
    #[default]
    Purchased,
    /// As if Ask to Buy sent the request to a parent.
    Pending,
    /// As if the buyer closed the purchase sheet.
    Cancelled,
    /// As if the card was declined.
    Declined,
    /// As if the store couldn't be reached; also fails loading products.
    Unavailable,
}

/// A store that sells "Inbox Pro" (or the products you give it) after a short wait, for previews,
/// emulators and screens built before the real products exist. Clones share their state, so keep
/// one to change [`DemoStore::set_answer`] after handing it to a [`PurchaseFlow`].
#[derive(Clone)]
pub struct DemoStore {
    products: Rc<Vec<Product>>,
    answer: Rc<Cell<DemoAnswer>>,
    bought: Rc<RefCell<Vec<Purchase>>>,
    in_browser: bool,
    delay: Duration,
}

impl Default for DemoStore {
    fn default() -> Self {
        Self::new()
    }
}

impl DemoStore {
    /// Inbox Pro at $29.99 a year or $4.99 a month.
    pub fn new() -> Self {
        Self {
            products: Rc::new(vec![
                Product::new("pro.yearly", "Inbox Pro", 29_990_000, "USD").period(Period::Year),
                Product::new("pro.monthly", "Inbox Pro", 4_990_000, "USD").period(Period::Month),
            ]),
            answer: Rc::default(),
            bought: Rc::default(),
            in_browser: false,
            delay: Duration::from_millis(900),
        }
    }

    pub fn products(mut self, products: Vec<Product>) -> Self {
        self.products = Rc::new(products);
        self
    }

    /// Behaves like Stripe Checkout: purchases "finish in the browser".
    pub fn in_browser(mut self) -> Self {
        self.in_browser = true;
        self.delay = Duration::from_millis(2400);
        self
    }

    pub fn set_answer(&self, answer: DemoAnswer) {
        self.answer.set(answer);
    }

    pub fn answer(&self) -> DemoAnswer {
        self.answer.get()
    }

    fn after<T: 'static>(&self, delay: Duration, value: T, cx: &mut App) -> Task<T> {
        let timer = cx.background_executor().timer(delay);
        cx.foreground_executor().spawn(async move {
            timer.await;
            value
        })
    }
}

impl Store for DemoStore {
    fn products(&self, ids: &[SharedString], cx: &mut App) -> Task<Result<Vec<Product>, StoreError>> {
        let result = if self.answer.get() == DemoAnswer::Unavailable {
            Err(StoreError::Unavailable("The store can't be reached right now.".into()))
        } else {
            Ok(ids.iter().filter_map(|id| self.products.iter().find(|p| &p.id == id).cloned()).collect())
        };
        self.after(Duration::from_millis(500), result, cx)
    }

    fn purchase(&self, product: &Product, cx: &mut App) -> Task<Result<Outcome, StoreError>> {
        let result = match self.answer.get() {
            DemoAnswer::Purchased => {
                let purchase = Purchase {
                    product_id: product.id.clone(),
                    transaction_id: format!("demo-{}", self.bought.borrow().len() + 1).into(),
                };
                self.bought.borrow_mut().push(purchase.clone());
                Ok(Outcome::Purchased(purchase))
            }
            DemoAnswer::Pending => Ok(Outcome::Pending),
            DemoAnswer::Cancelled => Ok(Outcome::Cancelled),
            DemoAnswer::Declined => Err(StoreError::Failed("Your card was declined.".into())),
            DemoAnswer::Unavailable => Err(StoreError::Unavailable("The store can't be reached right now.".into())),
        };
        self.after(self.delay, result, cx)
    }

    fn restore(&self, cx: &mut App) -> Task<Result<Vec<Purchase>, StoreError>> {
        let result = match self.answer.get() {
            DemoAnswer::Unavailable => Err(StoreError::Unavailable("The store can't be reached right now.".into())),
            _ => Ok(self.bought.borrow().clone()),
        };
        self.after(Duration::from_millis(700), result, cx)
    }

    fn in_browser(&self) -> bool {
        self.in_browser
    }

    fn name(&self) -> &'static str {
        "the demo store"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices() {
        assert_eq!(format_price(29_990_000, "USD"), "$29.99");
        assert_eq!(format_price(480_000_000, "JPY"), "¥480");
        assert_eq!(format_price(9_000_000, "CHF"), "CHF 9.00");
        assert_eq!(format_price(3_333_000_000, "KRW"), "₩3,333");
        assert_eq!(format_price(40_000_000_000, "KRW"), "₩40,000");
        assert_eq!(format_price(1_234_567_890_000, "KRW"), "₩1,234,568");
        assert_eq!(format_price(999_000_000, "KRW"), "₩999");
        assert_eq!(format_price(1_299_990_000, "USD"), "$1,299.99");
        let yearly = Product::new("y", "Pro", 29_990_000, "USD").period(Period::Year);
        let monthly = Product::new("m", "Pro", 4_990_000, "USD").period(Period::Month);
        assert_eq!(yearly.monthly_price().as_deref(), Some("$2.50 a month"));
        assert_eq!(monthly.monthly_price(), None);
        let both = [yearly.clone(), monthly.clone()];
        assert_eq!(saving(&yearly, &both), Some(50));
        assert_eq!(saving(&monthly, &both), None);
    }
}
