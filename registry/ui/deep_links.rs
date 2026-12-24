//! Deep links: open the app on a screen from a URL, on iOS, Android, macOS and the rest. One API
//! for custom schemes (`myapp://product/42`), iOS Universal Links and Android App Links
//! (`https://example.com/product/42`).
//!
//! Hand GPUI's URL events over before the app runs, then subscribe once it does:
//!
//! ```ignore
//! let app = gpui_platform::application();
//! crate::ui::deep_links::listen(&app);
//! app.run(|cx| {
//!     // Android only: crate::android::deep_links::listen(cx);
//!     crate::ui::deep_links::on_open_url(cx, |url, cx| { /* route it */ }).detach();
//! });
//! ```
//!
//! Every link reaches [`on_open_url`] exactly once, the one that launched the app included. Links
//! that arrive before anything subscribes wait for the first subscriber, so a window built after
//! launch still gets the launch link. [`initial_url`] only records which link launched the app.
//!
//! A URL is input from anyone: another app, a web page, a QR code. Route it through a [`Router`],
//! which takes only the schemes, domains and paths you list and decodes each part strictly, and
//! never let a link do more than show a screen. See /docs/components/deep-links for the
//! Info.plist, entitlement and manifest lines, and the files to host on your domain.

use std::{
    cell::{Cell, RefCell},
    fmt,
    rc::Rc,
};

use gpui::{App, AsyncApp, Global, SharedString, Subscription};

/// Longer URLs are refused before they are read.
const MAX_URL: usize = 2048;
/// Path segments and query pairs a link may carry.
const MAX_PARTS: usize = 32;

/// Sends the URLs the platform opens the app with to [`on_open_url`]: a custom scheme or a
/// Universal Link on iOS (at launch and while running), and `open` events on macOS. Call it before
/// `run`. Android delivers its links through `crate::android::deep_links::listen` instead.
pub fn listen(app: &gpui::Application) {
    app.on_open_urls(receive);
}

/// Hands links to [`on_open_url`] from outside GPUI, such as a platform callback that has no
/// `App`. They are delivered on GPUI's thread at its next turn. [`listen`] uses this.
pub fn receive(urls: Vec<String>) {
    INBOX.with(|inbox| {
        inbox.queue.borrow_mut().extend(urls);
        let app = inbox.app.borrow().clone();
        if let Some(app) = app {
            schedule(&app);
        }
    });
}

/// Opens `url` as if the system had, for links that arrive another way: a scanned QR code, a push
/// notification, a link inside the app, or a test. It reaches every [`on_open_url`] subscriber.
pub fn open(url: impl Into<String>, cx: &mut App) {
    ensure(cx);
    receive(vec![url.into()]);
}

/// Calls `handler` with every link the app is opened with, on GPUI's thread. Links already waiting,
/// such as the one that launched the app, arrive at the next turn. Drop the subscription to stop.
pub fn on_open_url(cx: &mut App, handler: impl FnMut(&str, &mut App) + 'static) -> Subscription {
    ensure(cx);
    let handlers = cx.global::<DeepLinks>().handlers.clone();
    let id = handlers.next.get();
    handlers.next.set(id + 1);
    handlers.list.borrow_mut().push((id, Rc::new(RefCell::new(handler))));
    if INBOX.with(|inbox| !inbox.queue.borrow().is_empty()) {
        schedule(&cx.to_async());
    }
    let weak = Rc::downgrade(&handlers);
    Subscription::new(move || {
        if let Some(handlers) = weak.upgrade() {
            handlers.list.borrow_mut().retain(|(other, _)| *other != id);
        }
    })
}

/// The link that launched the app, once it has been delivered, or `None` if the app was opened
/// from its icon. It is also passed to [`on_open_url`]; use this only to know how the app started,
/// such as to skip an onboarding screen, not to navigate a second time.
pub fn initial_url(cx: &mut App) -> Option<SharedString> {
    ensure(cx);
    cx.global::<DeepLinks>().initial.borrow().clone()
}

type Handler = Rc<RefCell<dyn FnMut(&str, &mut App)>>;

#[derive(Default)]
struct Handlers {
    next: Cell<usize>,
    list: RefCell<Vec<(usize, Handler)>>,
}

struct DeepLinks {
    handlers: Rc<Handlers>,
    initial: Rc<RefCell<Option<SharedString>>>,
    /// Still in the turn the app launched in: a link delivered now is the launch link.
    launching: Rc<Cell<bool>>,
}

impl Global for DeepLinks {}

/// Links that arrived and the app to deliver them to. Platform callbacks have no `App`, so they
/// leave links here; a task on GPUI's thread hands them on.
#[derive(Default)]
struct Inbox {
    queue: RefCell<Vec<String>>,
    app: RefCell<Option<AsyncApp>>,
    scheduled: Cell<bool>,
}

thread_local! {
    static INBOX: Inbox = Inbox::default();
}

fn ensure(cx: &mut App) {
    if cx.has_global::<DeepLinks>() {
        return;
    }
    let launching = Rc::new(Cell::new(true));
    cx.set_global(DeepLinks {
        handlers: Rc::default(),
        initial: Rc::default(),
        launching: launching.clone(),
    });
    let app = cx.to_async();
    INBOX.with(|inbox| *inbox.app.borrow_mut() = Some(app.clone()));
    // On iOS the launch link arrives in the same call that starts the app, before this runs; any
    // link after it was opened while the app was running.
    cx.spawn(async move |cx| {
        cx.update(deliver);
        launching.set(false);
    })
    .detach();
}

fn schedule(app: &AsyncApp) {
    if INBOX.with(|inbox| inbox.scheduled.replace(true)) {
        return;
    }
    let (executor, app) = (app.foreground_executor().clone(), app.clone());
    executor.spawn(async move { app.update(deliver) }).detach();
}

fn deliver(cx: &mut App) {
    INBOX.with(|inbox| inbox.scheduled.set(false));
    if !cx.has_global::<DeepLinks>() {
        return;
    }
    let links = cx.global::<DeepLinks>();
    let (handlers, initial, launching) = (links.handlers.clone(), links.initial.clone(), links.launching.get());
    // Until something subscribes, links wait.
    if handlers.list.borrow().is_empty() {
        if launching && let Some(first) = INBOX.with(|inbox| inbox.queue.borrow().first().cloned()) {
            initial.borrow_mut().get_or_insert_with(|| first.into());
        }
        return;
    }
    let urls = INBOX.with(|inbox| std::mem::take(&mut *inbox.queue.borrow_mut()));
    for url in urls {
        if launching {
            initial.borrow_mut().get_or_insert_with(|| url.clone().into());
        }
        // A handler may subscribe or unsubscribe others, so call a snapshot.
        let list: Vec<Handler> = handlers.list.borrow().iter().map(|(_, h)| h.clone()).collect();
        for handler in list {
            (handler.borrow_mut())(&url, cx);
        }
    }
}

/// Why a [`Router`] turned a link down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejected {
    /// Longer than 2,048 characters, or more than 32 path segments or query pairs.
    TooLong,
    /// Not `scheme://host/path`, or it holds spaces, control or non-ASCII characters, a user name
    /// or a port.
    Malformed,
    /// A scheme the router doesn't take, `http:` included.
    Scheme,
    /// An `https:` link to a domain the router doesn't take.
    Domain,
    /// A bad `%` escape, or a part that decodes to a slash, backslash, control character, `.` or
    /// `..`, or to text that isn't UTF-8.
    Encoding,
    /// No route matched the path, or the matching route turned its values down.
    NoRoute,
}

impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Rejected::TooLong => "The link is too long.",
            Rejected::Malformed => "The link isn't a valid URL.",
            Rejected::Scheme => "This app doesn't open that kind of link.",
            Rejected::Domain => "This app doesn't open links from that website.",
            Rejected::Encoding => "The link has characters this app doesn't accept.",
            Rejected::NoRoute => "This app has no screen for that link.",
        })
    }
}

/// A link taken apart: its path segments and query, each decoded once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Link {
    /// `myapp://product/42` and `https://example.com/product/42` both give `["product", "42"]`.
    pub segments: Vec<String>,
    pub query: Vec<(String, String)>,
}

/// The values a route matched: its `:name` segments and the link's query.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Params {
    values: Vec<(String, String)>,
    query: Vec<(String, String)>,
}

impl Params {
    /// The segment that matched `:name` in the route's pattern, decoded.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.values.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }

    /// The first `name=value` in the query, decoded, with `+` read as a space.
    pub fn query(&self, name: &str) -> Option<&str> {
        self.query.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

enum Segment {
    Literal(String),
    Param(String),
}

struct Route<T> {
    segments: Vec<Segment>,
    handler: Box<dyn Fn(&Params) -> Option<T>>,
}

/// Turns a link into one of your screens. It takes only the custom schemes and the `https:`
/// domains you list, and matches the path against patterns such as `/product/:id`. A route's
/// handler gets the decoded values and returns the screen, or `None` to turn them down: check
/// them there, as a link can say anything.
///
/// ```ignore
/// enum Screen { Product(u32), Settings }
///
/// let router = Router::new()
///     .scheme("myapp")
///     .domain("example.com")
///     .route("/product/:id", |p| p.get("id")?.parse().ok().map(Screen::Product))
///     .route("/settings", |_| Some(Screen::Settings));
///
/// assert!(matches!(router.resolve("myapp://product/42"), Ok(Screen::Product(42))));
/// ```
///
/// For a custom scheme the host is the first segment, so `myapp://product/42` and
/// `https://example.com/product/42` reach the same route.
pub struct Router<T> {
    schemes: Vec<String>,
    domains: Vec<String>,
    routes: Vec<Route<T>>,
}

impl<T> Default for Router<T> {
    fn default() -> Self {
        Self { schemes: Vec::new(), domains: Vec::new(), routes: Vec::new() }
    }
}

impl<T> Router<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes links in a custom scheme, such as `"myapp"` for `myapp://…`.
    pub fn scheme(mut self, scheme: &str) -> Self {
        self.schemes.push(scheme.to_ascii_lowercase());
        self
    }

    /// Takes `https://` links to this exact host, such as `"example.com"`: the domain of your
    /// Universal Links and App Links. A subdomain needs its own line.
    pub fn domain(mut self, domain: &str) -> Self {
        self.domains.push(domain.to_ascii_lowercase());
        self
    }

    /// Adds a route. Each segment of `pattern` is matched exactly, or as a value when it starts
    /// with `:`. Routes are tried in the order they were added.
    pub fn route(mut self, pattern: &str, handler: impl Fn(&Params) -> Option<T> + 'static) -> Self {
        let segments = pattern
            .split('/')
            .filter(|s| !s.is_empty())
            .map(|s| match s.strip_prefix(':') {
                Some(name) => Segment::Param(name.to_string()),
                None => Segment::Literal(s.to_string()),
            })
            .collect();
        self.routes.push(Route { segments, handler: Box::new(handler) });
        self
    }

    /// Checks `url` and takes it apart, without matching a route.
    pub fn parse(&self, url: &str) -> Result<Link, Rejected> {
        parse(url, &self.schemes, &self.domains)
    }

    /// The screen for `url`, or why there isn't one.
    pub fn resolve(&self, url: &str) -> Result<T, Rejected> {
        let link = self.parse(url)?;
        for route in &self.routes {
            if route.segments.len() != link.segments.len() {
                continue;
            }
            let mut values = Vec::new();
            let matched = route.segments.iter().zip(&link.segments).all(|(pattern, segment)| match pattern {
                Segment::Literal(literal) => literal == segment,
                Segment::Param(name) => {
                    values.push((name.clone(), segment.clone()));
                    true
                }
            });
            if !matched {
                continue;
            }
            let params = Params { values, query: link.query.clone() };
            if let Some(screen) = (route.handler)(&params) {
                return Ok(screen);
            }
        }
        Err(Rejected::NoRoute)
    }
}

fn parse(url: &str, schemes: &[String], domains: &[String]) -> Result<Link, Rejected> {
    if url.len() > MAX_URL {
        return Err(Rejected::TooLong);
    }
    // iOS and Android hand URLs over percent-encoded; anything else raw is suspect.
    if !url.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(Rejected::Malformed);
    }
    let (scheme, rest) = url.split_once(':').ok_or(Rejected::Malformed)?;
    let valid_scheme = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    if !valid_scheme {
        return Err(Rejected::Malformed);
    }
    let rest = rest.strip_prefix("//").ok_or(Rejected::Malformed)?;
    // The fragment never reaches a route.
    let rest = rest.split('#').next().unwrap_or_default();
    let (rest, query) = rest.split_once('?').unwrap_or((rest, ""));
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    // `https://example.com@evil.com/` and ports are how links pretend to be somewhere else.
    if host.contains(['@', ':', '[', ']', '%']) {
        return Err(Rejected::Malformed);
    }
    let (scheme, host) = (scheme.to_ascii_lowercase(), host.to_ascii_lowercase());

    let mut segments = Vec::new();
    if schemes.contains(&scheme) {
        if !host.is_empty() {
            segments.push(decode(&host, false)?);
        }
    } else if scheme == "https" {
        if !domains.contains(&host) {
            return Err(Rejected::Domain);
        }
    } else {
        return Err(Rejected::Scheme);
    }
    for part in path.split('/').filter(|s| !s.is_empty()) {
        segments.push(decode(part, false)?);
        if segments.len() > MAX_PARTS {
            return Err(Rejected::TooLong);
        }
    }

    let mut pairs = Vec::new();
    for pair in query.split('&').filter(|s| !s.is_empty()) {
        if pairs.len() == MAX_PARTS {
            return Err(Rejected::TooLong);
        }
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        pairs.push((decode(key, true)?, decode(value, true)?));
    }
    Ok(Link { segments, query: pairs })
}

/// Percent-decodes one path segment or query part, once. A query may hold a slash; a segment may
/// not, or `%2F` could add a level the route never had.
fn decode(part: &str, query: bool) -> Result<String, Rejected> {
    let bytes = part.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hex = bytes.get(i + 1..i + 3).ok_or(Rejected::Encoding)?;
                let hex = std::str::from_utf8(hex).map_err(|_| Rejected::Encoding)?;
                if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(Rejected::Encoding);
                }
                out.push(u8::from_str_radix(hex, 16).map_err(|_| Rejected::Encoding)?);
                i += 3;
            }
            b'+' if query => {
                out.push(b' ');
                i += 1;
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    let text = String::from_utf8(out).map_err(|_| Rejected::Encoding)?;
    let bad_char = text.chars().any(|c| c.is_control() || c == '\\' || (!query && c == '/'));
    if bad_char || (!query && (text == "." || text == "..")) {
        return Err(Rejected::Encoding);
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    enum Screen {
        Product(u32),
        Search(String),
        Demo(String),
    }

    fn router() -> Router<Screen> {
        Router::new()
            .scheme("myapp")
            .domain("example.com")
            .route("/product/:id", |p| p.get("id")?.parse().ok().map(Screen::Product))
            .route("/search", |p| Some(Screen::Search(p.query("q")?.to_string())))
            .route("/demo/:name", |p| {
                let name = p.get("name")?;
                (name == "paywall").then(|| Screen::Demo(name.to_string()))
            })
    }

    #[test]
    fn scheme_and_domain_reach_the_same_route() {
        let router = router();
        assert_eq!(router.resolve("myapp://product/42"), Ok(Screen::Product(42)));
        assert_eq!(router.resolve("MyApp://Product/42"), Ok(Screen::Product(42)));
        assert_eq!(router.resolve("myapp:///product/42"), Ok(Screen::Product(42)));
        assert_eq!(router.resolve("https://example.com/product/42"), Ok(Screen::Product(42)));
        assert_eq!(router.resolve("https://EXAMPLE.com/product/42/"), Ok(Screen::Product(42)));
        assert_eq!(router.resolve("https://example.com/product/42?ref=mail#top"), Ok(Screen::Product(42)));
    }

    #[test]
    fn turns_down_other_schemes_and_hosts() {
        let router = router();
        assert_eq!(router.resolve("http://example.com/product/42"), Err(Rejected::Scheme));
        assert_eq!(router.resolve("javascript://product/42"), Err(Rejected::Scheme));
        assert_eq!(router.resolve("https://evil.com/product/42"), Err(Rejected::Domain));
        assert_eq!(router.resolve("https://shop.example.com/product/42"), Err(Rejected::Domain));
        assert_eq!(router.resolve("https://example.com@evil.com/product/42"), Err(Rejected::Malformed));
        assert_eq!(router.resolve("https://example.com:8443/product/42"), Err(Rejected::Malformed));
        assert_eq!(router.resolve("myapp:product/42"), Err(Rejected::Malformed));
        assert_eq!(router.resolve("product/42"), Err(Rejected::Malformed));
    }

    #[test]
    fn decodes_each_segment_once_and_strictly() {
        let router = router();
        assert_eq!(router.resolve("myapp://search?q=red+shoes%21"), Ok(Screen::Search("red shoes!".into())));
        assert_eq!(router.resolve("myapp://search?q=%E2%82%AC"), Ok(Screen::Search("€".into())));
        // %2F can't add a segment, and nothing decodes twice.
        assert_eq!(router.resolve("myapp://demo/..%2Fadmin"), Err(Rejected::Encoding));
        assert_eq!(router.resolve("myapp://demo/%2e%2e"), Err(Rejected::Encoding));
        assert_eq!(router.resolve("myapp://demo/pay%2577all"), Err(Rejected::NoRoute));
        assert_eq!(router.resolve("myapp://demo/a%5Cb"), Err(Rejected::Encoding));
        assert_eq!(router.resolve("myapp://demo/%00"), Err(Rejected::Encoding));
        assert_eq!(router.resolve("myapp://demo/%zz"), Err(Rejected::Encoding));
        assert_eq!(router.resolve("myapp://demo/%E2%82"), Err(Rejected::Encoding));
        assert_eq!(router.resolve("myapp://demo/pay wall"), Err(Rejected::Malformed));
        assert_eq!(router.resolve("myapp://demo/€"), Err(Rejected::Malformed));
    }

    #[test]
    fn routes_check_their_values() {
        let router = router();
        assert_eq!(router.resolve("myapp://product/abc"), Err(Rejected::NoRoute));
        assert_eq!(router.resolve("myapp://product/-1"), Err(Rejected::NoRoute));
        assert_eq!(router.resolve("myapp://product"), Err(Rejected::NoRoute));
        assert_eq!(router.resolve("myapp://product/1/2"), Err(Rejected::NoRoute));
        assert_eq!(router.resolve("myapp://demo/settings"), Err(Rejected::NoRoute));
        assert_eq!(router.resolve("myapp://demo/paywall"), Ok(Screen::Demo("paywall".into())));
        assert_eq!(router.resolve("myapp://search"), Err(Rejected::NoRoute));
    }

    #[test]
    fn caps_the_size() {
        let router = router();
        let long = format!("myapp://product/{}", "1".repeat(MAX_URL));
        assert_eq!(router.resolve(&long), Err(Rejected::TooLong));
        let deep = format!("myapp://{}", "a/".repeat(MAX_PARTS + 1));
        assert_eq!(router.resolve(&deep), Err(Rejected::TooLong));
        let wide = format!("myapp://search?{}", "a=1&".repeat(MAX_PARTS + 1));
        assert_eq!(router.resolve(&wide), Err(Rejected::TooLong));
    }
}
