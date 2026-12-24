//! Native tests for registry/ui/haptics.rs, share.rs and review.rs, and for the iOS and Android
//! components that play haptics. The Simulator and the emulator can't be felt, so a recording
//! backend stands in for the Taptic Engine and the vibrator. Run them on macOS with:
//!
//! ```sh
//! cargo test --features gpui_platform/runtime_shaders,gpui/test-support
//! ```

use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, Context, IntoElement, Modifiers, ParentElement as _, Render, Styled as _, TestAppContext, Window, div, point,
    px,
};

use crate::ui::haptics::{self, Feedback, Haptics, Impact, Notification};
use crate::ui::review::{self, ReviewError};
use crate::ui::share::{self, Share, ShareError};

/// Remembers every feedback it was asked to play.
#[derive(Clone, Default)]
struct Recorder(Rc<RefCell<Vec<Feedback>>>);

impl Haptics for Recorder {
    fn play(&self, feedback: Feedback, _: &mut App) {
        self.0.borrow_mut().push(feedback);
    }
}

impl Recorder {
    fn install(cx: &mut TestAppContext) -> Self {
        let recorder = Self::default();
        cx.update(|cx| {
            crate::theme::init(cx);
            haptics::init(recorder.clone(), cx);
        });
        recorder
    }

    fn take(&self) -> Vec<Feedback> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}

#[gpui::test]
fn haptics_play_through_the_installed_backend(cx: &mut TestAppContext) {
    cx.update(|cx| {
        // Before a backend is installed, nothing plays and nothing panics.
        haptics::selection(cx);
        assert!(haptics::enabled(cx));
    });
    let recorder = Recorder::install(cx);
    cx.update(|cx| {
        haptics::impact(Impact::Rigid, cx);
        haptics::selection(cx);
        haptics::notification(Notification::Warning, cx);
        haptics::toggle(true, cx);
        haptics::threshold(false, cx);
    });
    assert_eq!(
        recorder.take(),
        vec![
            Feedback::Impact(Impact::Rigid),
            Feedback::Selection,
            Feedback::Notification(Notification::Warning),
            Feedback::Toggle(true),
            Feedback::Threshold(false),
        ]
    );
}

#[gpui::test]
fn haptics_turned_off_stay_off_when_a_backend_is_installed_later(cx: &mut TestAppContext) {
    let recorder = Recorder::install(cx);
    cx.update(|cx| {
        haptics::set_enabled(false, cx);
        haptics::selection(cx);
        // Installing again (as a hot reload might) keeps the app's choice.
        haptics::init(recorder.clone(), cx);
        haptics::selection(cx);
        assert!(!haptics::enabled(cx));
        haptics::set_enabled(true, cx);
        haptics::selection(cx);
    });
    assert_eq!(recorder.take(), vec![Feedback::Selection]);
}

#[gpui::test]
async fn share_and_review_answer_unavailable_without_a_backend(cx: &mut TestAppContext) {
    let shared = cx.update(|cx| {
        assert!(!share::available(cx));
        share::share(Share::url("https://hyuskui.com"), cx)
    });
    assert!(matches!(shared.await, Err(ShareError::Unavailable(_))));
    let empty = cx.update(|cx| share::share(Share::message(""), cx));
    assert!(matches!(empty.await, Err(ShareError::Unavailable(_))));
    let reviewed = cx.update(review::request_review);
    assert!(matches!(reviewed.await, Err(ReviewError::Unavailable(_))));
}

/// One component at the window's top-left corner.
struct Host(Box<dyn Fn(&mut Window, &mut Context<Host>) -> gpui::AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(300.0)).child((self.0)(window, cx))
    }
}

fn host(render: impl Fn(&mut Window, &mut Context<Host>) -> gpui::AnyElement + 'static) -> Host {
    Host(Box::new(render))
}

fn click(cx: &mut gpui::VisualTestContext, x: f32, y: f32) {
    cx.simulate_click(point(px(x), px(y)), Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn ios_switch_taps_as_it_flips_unless_told_not_to(cx: &mut TestAppContext) {
    use crate::ios::switch::Switch;
    let recorder = Recorder::install(cx);
    let (_, cx) = cx.add_window_view(|_, _| {
        host(|_, _| {
            div()
                .flex()
                .child(Switch::new("on", true).on_toggle(|_, _, _| {}))
                .child(Switch::new("quiet", false).haptics(false).on_toggle(|_, _, _| {}))
                .into_any_element()
        })
    });
    // The 51x31 track sits 6.5pt down inside its 44pt hit area.
    click(cx, 25.0, 22.0);
    click(cx, 76.0, 22.0);
    assert_eq!(recorder.take(), vec![Feedback::Toggle(false)]);
}

#[gpui::test]
fn ios_segmented_control_ticks_only_when_the_choice_changes(cx: &mut TestAppContext) {
    use crate::ios::segmented_control::SegmentedControl;
    let recorder = Recorder::install(cx);
    let (_, cx) = cx.add_window_view(|_, _| {
        host(|_, _| {
            SegmentedControl::new("period")
                .segment("Day")
                .segment("Week")
                .segment("Month")
                .selected(0)
                .on_select(|_, _, _| {})
                .into_any_element()
        })
    });
    click(cx, 50.0, 16.0);
    assert_eq!(recorder.take(), vec![]);
    click(cx, 150.0, 16.0);
    assert_eq!(recorder.take(), vec![Feedback::Selection]);
}

#[gpui::test]
fn ios_stepper_ticks_on_each_step(cx: &mut TestAppContext) {
    use crate::ios::stepper::Stepper;
    let recorder = Recorder::install(cx);
    let (_, cx) = cx.add_window_view(|_, _| {
        host(|_, _| {
            Stepper::new("guests", 2)
                .range(1, 8)
                .on_change(|_, _, _| {})
                .into_any_element()
        })
    });
    // − then +, in the 94x32 capsule.
    click(cx, 20.0, 16.0);
    click(cx, 74.0, 16.0);
    assert_eq!(recorder.take(), vec![Feedback::Selection, Feedback::Selection]);
}

#[gpui::test]
fn android_switch_plays_the_toggle_haptic(cx: &mut TestAppContext) {
    use crate::android::switch::Switch;
    let recorder = Recorder::install(cx);
    let (_, cx) =
        cx.add_window_view(|_, _| host(|_, _| Switch::new("wifi", false).on_toggle(|_, _, _| {}).into_any_element()));
    click(cx, 26.0, 16.0);
    assert_eq!(recorder.take(), vec![Feedback::Toggle(true)]);
}
