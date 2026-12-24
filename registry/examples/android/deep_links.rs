//! Deep Links
//!
//! A link opens a product page, with Back leading to the shop. Tap a link below, or send one with
//! adb while this demo is open: adb shell am start -a android.intent.action.VIEW -d
//! hyuskui://product/2. Links the app has no route for are turned down, and the reason shows under
//! them.
//! @order 16

use std::rc::Rc;

use gpui::{div, prelude::*, px, App, Context, SharedString, Subscription, Window};

use crate::android::kit::{colors, modal_focus, on_back, symbols, text, TypeScale};
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::top_app_bar::{page_background, TopAppBar};
use crate::ui::deep_links::{self, Router};

const PRODUCTS: [(&str, &str); 3] = [("Canvas Tote", "$38"), ("Field Notebook", "$14"), ("Desk Lamp", "$89")];

/// Links to try: two this app opens, two it turns down.
const LINKS: [(&str, &str, bool); 4] = [
    ("Field Notebook", "hyuskui://product/2", true),
    ("Desk Lamp, as an App Link", "https://ui.hyuskui.com/product/3", true),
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
    /// The product on screen, and how it was opened.
    open: Option<(usize, &'static str)>,
    /// Why the last link wasn't opened.
    status: Option<SharedString>,
    links: Option<Subscription>,
}

impl Render for DeepLinksDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.links.is_none() {
            let router = router();
            let this = cx.entity().downgrade();
            self.links = Some(deep_links::on_open_url(cx, move |url, cx| {
                let result = router.resolve(url);
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(ix) => {
                            let source = if url.starts_with("https:") { "App Link" } else { "hyuskui:// link" };
                            this.open = Some((ix, source));
                            this.status = None;
                        }
                        Err(rejected) => this.status = Some(format!("Not opened: {rejected}").into()),
                    }
                    cx.notify();
                });
            }));
        }

        // The product page holds focus, so Back closes it before it reaches the gallery.
        let focus = modal_focus("deep-links-product", self.open.is_some(), window, cx);
        let this = cx.entity();
        if let Some((ix, source)) = self.open {
            let (name, price) = PRODUCTS[ix];
            let back: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |_, cx| {
                this.update(cx, |this, cx| {
                    this.open = None;
                    cx.notify();
                })
            });
            let tap_back = back.clone();
            return on_back(div().id("product").track_focus(&focus), Some(back))
                .size_full()
                .bg(page_background(cx))
                .child(
                    TopAppBar::new("product-bar", name).navigation(symbols::ARROW_BACK, move |w, cx| tap_back(w, cx)).child(
                        List::new()
                            .group(
                                ListGroup::new()
                                    .item(ListItem::new("price", "Price").supporting(price))
                                    .item(ListItem::new("number", "Product").supporting(format!("No. {}", ix + 1))),
                            )
                            .group(ListGroup::new().item(ListItem::new("source", "Opened from").supporting(source))),
                    ),
                )
                .into_any_element();
        }

        let mut products = ListGroup::new();
        for (ix, (name, price)) in PRODUCTS.iter().enumerate() {
            let this = this.clone();
            products = products.item(ListItem::new(("product", ix), *name).avatar(&name[..1]).trailing_text(*price).on_click(
                move |_, cx| {
                    this.update(cx, |this, cx| {
                        this.open = Some((ix, "Shop"));
                        cx.notify();
                    })
                },
            ));
        }
        let mut links = ListGroup::new();
        for (ix, (title, url, opens)) in LINKS.iter().enumerate() {
            let icon = if *opens { symbols::LINK } else { symbols::BLOCK };
            links = links.item(
                ListItem::new(("link", ix), *title)
                    .supporting(*url)
                    .icon(icon)
                    .on_click(move |_, cx| deep_links::open(*url, cx)),
            );
        }
        let note = self.status.clone().unwrap_or_else(|| "Each opens the way Chrome, Messages or a QR code would.".into());
        div()
            .size_full()
            .bg(page_background(cx))
            .child(
                TopAppBar::new("shop", "Shop").large(true).child(
                    div().flex().flex_col().child(List::new().group(products).group(links)).child(
                        div()
                            .px(px(32.0))
                            .pb(px(16.0))
                            .type_scale(text::BODY_SMALL)
                            .text_color(colors(cx).on_surface_variant)
                            .child(note),
                    ),
                ),
            )
            .into_any_element()
    }
}
