//! Deep Links
//!
//! A link opens a product page in the navigation stack, with Back leading to the shop. Tap a link
//! below, or open hyuskui://product/2 from Safari or the Simulator while this demo is open. Links
//! the app has no route for are turned down, and the reason shows under them.
//! @order 20

use gpui::{div, prelude::*, Context, Entity, SharedString, Subscription, WeakEntity, Window};

use crate::icons::{LINK, SHIELD_ALERT, TAG};
use crate::ios::kit::system;
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::nav_stack::{NavPage, NavStack};
use crate::ui::deep_links::{self, Router};

const PRODUCTS: [(&str, &str); 3] = [("Canvas Tote", "$38"), ("Field Notebook", "$14"), ("Desk Lamp", "$89")];

/// Links to try: two this app opens, two it turns down.
const LINKS: [(&str, &str, bool); 4] = [
    ("Field Notebook", "hyuskui://product/2", true),
    ("Desk Lamp, as a Universal Link", "https://ui.hyuskui.com/product/3", true),
    ("A path that climbs out", "hyuskui://product/..%2Fadmin", false),
    ("A plain http link", "http://ui.hyuskui.com/product/1", false),
];

/// The product a link names, by its number in the shop. Anything else is turned down.
fn router() -> Router<usize> {
    Router::new().scheme("hyuskui").domain("ui.hyuskui.com").route("/product/:id", |p| {
        let id: usize = p.get("id")?.parse().ok()?;
        (1..=PRODUCTS.len()).contains(&id).then_some(id - 1)
    })
}

#[derive(Default)]
pub struct DeepLinksDemo {
    stack: Option<Entity<NavStack>>,
    _links: Option<Subscription>,
}

impl Render for DeepLinksDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.stack.is_none() {
            let shop = cx.new(|_| ShopPage { stack: WeakEntity::new_invalid(), status: None });
            let stack = cx.new(|cx| {
                let weak = cx.entity().downgrade();
                shop.update(cx, |shop, _| shop.stack = weak);
                NavStack::new(NavPage::new("Shop", shop.clone()).large_title(true).grouped(true))
            });
            let router = router();
            let (nav, page) = (stack.downgrade(), shop.downgrade());
            self._links = Some(deep_links::on_open_url(cx, move |url, cx| match router.resolve(url) {
                Ok(ix) => {
                    let _ = page.update(cx, |shop, cx| {
                        shop.status = None;
                        cx.notify();
                    });
                    let source = if url.starts_with("https:") { "Universal Link" } else { "hyuskui:// link" };
                    let _ = nav.update(cx, |nav, cx| nav.push_from_root(product(ix, source, cx), cx));
                }
                Err(rejected) => {
                    let _ = page.update(cx, |shop, cx| {
                        shop.status = Some(format!("Not opened: {rejected}").into());
                        cx.notify();
                    });
                }
            }));
            self.stack = Some(stack);
        }
        div().size_full().children(self.stack.clone())
    }
}

struct ShopPage {
    stack: WeakEntity<NavStack>,
    /// Why the last link wasn't opened.
    status: Option<SharedString>,
}

impl Render for ShopPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut products = ListSection::new();
        for (ix, (name, price)) in PRODUCTS.iter().enumerate() {
            let stack = self.stack.clone();
            products = products.row(
                ListRow::new(("product", ix), *name).icon(TAG, system::orange()).value(*price).chevron(true).on_click(
                    move |_, _, cx| {
                        let _ = stack.update(cx, |nav, cx| nav.push(product(ix, "Shop", cx), cx));
                    },
                ),
            );
        }

        let mut links = ListSection::new().footer(
            self.status.clone().unwrap_or_else(|| "Each opens the way Safari, Messages or a QR code would.".into()),
        );
        for (ix, (title, url, opens)) in LINKS.iter().enumerate() {
            let (icon, color) = if *opens { (LINK, system::blue()) } else { (SHIELD_ALERT, system::red()) };
            links = links.row(
                ListRow::new(("link", ix), *title)
                    .subtitle(*url)
                    .icon(icon, color)
                    .on_click(move |_, _, cx| deep_links::open(*url, cx)),
            );
        }

        List::new().section(products).section(links)
    }
}

fn product(ix: usize, source: &'static str, cx: &mut Context<NavStack>) -> NavPage {
    let (name, _) = PRODUCTS[ix];
    let page = cx.new(|_| ProductPage { ix, source });
    NavPage::new(name, page).grouped(true)
}

struct ProductPage {
    ix: usize,
    source: &'static str,
}

impl Render for ProductPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let (name, price) = PRODUCTS[self.ix];
        List::new()
            .section(
                ListSection::new()
                    .row(ListRow::new("name", "Name").value(name))
                    .row(ListRow::new("price", "Price").value(price))
                    .row(ListRow::new("number", "Product").value(format!("No. {}", self.ix + 1))),
            )
            .section(
                ListSection::new()
                    .footer("Back leads to the shop, wherever you were when the link came in.")
                    .row(ListRow::new("source", "Opened From").value(self.source)),
            )
    }
}
