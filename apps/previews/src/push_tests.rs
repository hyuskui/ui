//! Native tests for how registry/ui/push.rs delivers what a backend reports. The JSON helpers'
//! tests live in push.rs; these need gpui's test-support. Run them on macOS with:
//!
//! ```sh
//! cargo test --features gpui_platform/runtime_shaders,gpui/test-support push
//! ```

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{Subscription, TestAppContext};

use crate::ui::{
    deep_links,
    push::{self, DemoPush, Event, Local, Notification, Permission, PushError, Service, Token, When},
};

fn notification(id: &str, url: Option<&str>) -> Notification {
    Notification {
        id: id.into(),
        title: "Order shipped".into(),
        data: url.map(|url| vec![("url".into(), url.into())]).unwrap_or_default(),
        remote: true,
        ..Default::default()
    }
}

/// Subscribes to taps and returns the ids tapped so far.
fn taps(cx: &mut TestAppContext) -> (Rc<RefCell<Vec<String>>>, Subscription) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let subscription = cx.update(|cx| push::on_tap(cx, move |n, _| log.borrow_mut().push(n.id.to_string())));
    (seen, subscription)
}

#[gpui::test]
fn the_launch_tap_waits_for_a_subscriber_and_arrives_once(cx: &mut TestAppContext) {
    cx.update(|cx| push::init(DemoPush::new(), cx));
    // The platform reports the tap that launched the app before any window subscribes.
    push::receive(Event::Tapped {
        notification: notification("launch", None),
        launched: true,
    });
    cx.run_until_parked();
    let (seen, _subscription) = taps(cx);
    cx.run_until_parked();
    assert_eq!(*seen.borrow(), ["launch"]);
    assert_eq!(
        cx.update(|cx| push::initial_notification(cx))
            .map(|n| n.id.to_string())
            .as_deref(),
        Some("launch")
    );

    // A later tap is not the launch one.
    push::receive(Event::Tapped {
        notification: notification("later", None),
        launched: false,
    });
    cx.run_until_parked();
    assert_eq!(*seen.borrow(), ["launch", "later"]);
    assert_eq!(
        cx.update(|cx| push::initial_notification(cx))
            .map(|n| n.id.to_string())
            .as_deref(),
        Some("launch")
    );
}

#[gpui::test]
fn foreground_notifications_reach_every_subscriber(cx: &mut TestAppContext) {
    cx.update(|cx| push::init(DemoPush::new(), cx));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let _subscription =
        cx.update(|cx| push::on_notification(cx, move |n, _| log.borrow_mut().push(n.title.to_string())));
    push::receive(Event::Received(notification("a", None)));
    cx.run_until_parked();
    assert_eq!(*seen.borrow(), ["Order shipped"]);
    // Received notifications are never mistaken for taps.
    assert_eq!(cx.update(|cx| push::initial_notification(cx)), None);
}

#[gpui::test]
fn register_resolves_with_the_token_or_the_failure(cx: &mut TestAppContext) {
    cx.update(|cx| push::init(DemoPush::new(), cx));
    let registered = cx.update(push::register);
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    let token = cx
        .foreground_executor()
        .block_test(registered)
        .expect("the demo backend gives a token");
    assert_eq!(token.service, Service::Demo);
    assert_eq!(cx.update(|cx| push::token(cx)), Some(token));

    // No backend: register says so instead of waiting forever.
    cx.update(|cx| push::init(NoBackend, cx));
    let registered = cx.update(push::register);
    cx.run_until_parked();
    assert!(matches!(
        cx.foreground_executor().block_test(registered),
        Err(PushError::Unavailable(_))
    ));
}

#[gpui::test]
fn token_refreshes_reach_on_token(cx: &mut TestAppContext) {
    cx.update(|cx| push::init(DemoPush::new(), cx));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let _subscription = cx.update(|cx| push::on_token(cx, move |t, _| log.borrow_mut().push(t.value.to_string())));
    push::receive(Event::Token(Token {
        service: Service::Fcm,
        value: "first".into(),
    }));
    push::receive(Event::Token(Token {
        service: Service::Fcm,
        value: "rotated".into(),
    }));
    cx.run_until_parked();
    assert_eq!(*seen.borrow(), ["first", "rotated"]);
    assert_eq!(
        cx.update(|cx| push::token(cx)).map(|t| t.value.to_string()).as_deref(),
        Some("rotated")
    );
}

#[gpui::test]
fn open_links_sends_a_tapped_url_through_deep_links(cx: &mut TestAppContext) {
    cx.update(|cx| push::init(DemoPush::new(), cx));
    let links = Rc::new(RefCell::new(Vec::new()));
    let log = links.clone();
    let _links = cx.update(|cx| deep_links::on_open_url(cx, move |url, _| log.borrow_mut().push(url.to_string())));
    let _open = cx.update(push::open_links);
    push::receive(Event::Tapped {
        notification: notification("plain", None),
        launched: false,
    });
    push::receive(Event::Tapped {
        notification: notification("link", Some("myapp://product/2")),
        launched: false,
    });
    // A link in a notification that only arrived is not opened: the user didn't tap it.
    push::receive(Event::Received(notification("shown", Some("myapp://product/3"))));
    cx.run_until_parked();
    assert_eq!(*links.borrow(), ["myapp://product/2"]);
}

#[gpui::test]
fn demo_notifications_arrive_on_time_unless_cancelled(cx: &mut TestAppContext) {
    let demo = DemoPush::new().with_permission(Permission::Granted);
    cx.update(|cx| push::init(demo, cx));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let _subscription = cx.update(|cx| push::on_notification(cx, move |n, _| log.borrow_mut().push(n.id.to_string())));
    let kept = Local::new("Kept", "", When::After(Duration::from_secs(5))).id("kept");
    let dropped = Local::new("Dropped", "", When::After(Duration::from_secs(5))).id("dropped");
    for local in [kept, dropped] {
        let scheduled = cx.update(|cx| push::schedule(local, cx));
        cx.run_until_parked();
        assert!(cx.foreground_executor().block_test(scheduled).is_ok());
    }
    cx.update(|cx| push::cancel("dropped", cx));
    cx.executor().advance_clock(Duration::from_secs(4));
    cx.run_until_parked();
    assert!(seen.borrow().is_empty());
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert_eq!(*seen.borrow(), ["kept"]);
}

/// A backend that refuses everything, like an app that never called init.
struct NoBackend;

impl push::Backend for NoBackend {
    fn permission(&self, _: &mut gpui::App) -> gpui::Task<Permission> {
        gpui::Task::ready(Permission::Denied)
    }

    fn request_permission(&self, _: bool, _: &mut gpui::App) -> gpui::Task<Permission> {
        gpui::Task::ready(Permission::Denied)
    }

    fn register(&self, _: &mut gpui::App) {
        push::receive(Event::RegisterFailed(PushError::Unavailable("none".into())));
    }

    fn schedule(&self, _: &Local, _: &mut gpui::App) -> gpui::Task<Result<(), PushError>> {
        gpui::Task::ready(Err(PushError::Unavailable("none".into())))
    }

    fn cancel(&self, _: &str, _: &mut gpui::App) {}

    fn service(&self) -> Service {
        Service::Demo
    }
}
