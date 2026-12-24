//! Native tests for how registry/ui/deep_links.rs delivers links. The router's own tests live in
//! deep_links.rs; these need gpui's test-support, which users' crates may not have. Run them on
//! macOS with:
//!
//! ```sh
//! cargo test --features gpui_platform/runtime_shaders,gpui/test-support deep_links
//! ```

use std::{cell::RefCell, rc::Rc};

use gpui::{Subscription, TestAppContext};

use crate::ui::deep_links;

/// Subscribes and returns what the subscriber has been given so far.
fn subscribe(cx: &mut TestAppContext) -> (Rc<RefCell<Vec<String>>>, Subscription) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let subscription = cx.update(|cx| deep_links::on_open_url(cx, move |url, _| log.borrow_mut().push(url.into())));
    (seen, subscription)
}

#[gpui::test]
fn the_launch_link_waits_for_a_subscriber_and_arrives_once(cx: &mut TestAppContext) {
    // As on iOS: the platform hands the link over before anything has subscribed.
    deep_links::receive(vec!["myapp://product/1".into()]);
    let (seen, _subscription) = subscribe(cx);
    cx.run_until_parked();
    assert_eq!(*seen.borrow(), ["myapp://product/1"]);
    assert_eq!(cx.update(deep_links::initial_url).as_deref(), Some("myapp://product/1"));

    cx.run_until_parked();
    assert_eq!(seen.borrow().len(), 1);
}

#[gpui::test]
fn links_while_running_arrive_in_order_and_are_not_the_launch_link(cx: &mut TestAppContext) {
    let (seen, _subscription) = subscribe(cx);
    cx.run_until_parked();
    assert_eq!(cx.update(deep_links::initial_url), None);

    // The same link twice is two taps.
    deep_links::receive(vec!["myapp://a".into(), "myapp://b".into()]);
    cx.update(|cx| deep_links::open("myapp://a", cx));
    cx.run_until_parked();
    assert_eq!(*seen.borrow(), ["myapp://a", "myapp://b", "myapp://a"]);
    assert_eq!(cx.update(deep_links::initial_url), None);
}

#[gpui::test]
fn every_subscriber_gets_each_link_until_it_drops(cx: &mut TestAppContext) {
    let (first, first_subscription) = subscribe(cx);
    let (second, _second_subscription) = subscribe(cx);
    cx.update(|cx| deep_links::open("myapp://one", cx));
    cx.run_until_parked();
    drop(first_subscription);
    cx.update(|cx| deep_links::open("myapp://two", cx));
    cx.run_until_parked();
    assert_eq!(*first.borrow(), ["myapp://one"]);
    assert_eq!(*second.borrow(), ["myapp://one", "myapp://two"]);
}

#[gpui::test]
fn links_with_nobody_listening_wait_for_the_next_subscriber(cx: &mut TestAppContext) {
    let (_, subscription) = subscribe(cx);
    cx.run_until_parked();
    drop(subscription);
    cx.update(|cx| deep_links::open("myapp://later", cx));
    cx.run_until_parked();
    let (seen, _subscription) = subscribe(cx);
    cx.run_until_parked();
    assert_eq!(*seen.borrow(), ["myapp://later"]);
}
