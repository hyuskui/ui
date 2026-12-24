//! Haptics
//!
//! Tap a row to feel it: impacts, a selection tick, the three notifications, and Android's own
//! toggle and gesture threshold haptics. Turn Haptics off to silence the whole app, as a setting
//! would. The browser has no vibrator, so there they play nothing.
//! @order 16

use gpui::{prelude::*, App, Context, SharedString, Window};

use crate::android::kit::symbols;
use crate::android::list::{List, ListGroup, ListItem};
use crate::android::switch::Switch;
use crate::android::top_app_bar::TopAppBar;
use crate::ui::haptics::{self, Feedback, Impact, Notification};

#[derive(Default)]
pub struct HapticsDemo {
    played: Option<SharedString>,
}

impl HapticsDemo {
    fn row(&self, label: &'static str, supporting: &'static str, feedback: Feedback, cx: &mut Context<Self>) -> ListItem {
        let played = self.played.as_ref().is_some_and(|p| p == label);
        let play = cx.listener(move |this, _: &(), _, cx| {
            haptics::play(feedback, cx);
            this.played = Some(label.into());
            cx.notify();
        });
        let item = ListItem::new(label, label).supporting(supporting).on_click(move |window, cx| play(&(), window, cx));
        if played { item.trailing_text("Played") } else { item }
    }
}

impl Render for HapticsDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let set_enabled = move |on: &bool, _: &mut Window, cx: &mut App| {
            // The switch plays its own toggle haptic before this turns haptics off.
            haptics::set_enabled(*on, cx);
            this.update(cx, |_, cx| cx.notify());
        };
        TopAppBar::new("haptics", "Haptics").navigation(symbols::ARROW_BACK, |_, _| {}).child(
            List::new()
                .group(
                    ListGroup::new()
                        .item(self.row("Light impact", "A small piece clicks into place", Feedback::Impact(Impact::Light), cx))
                        .item(self.row("Medium impact", "A card snaps to a slot", Feedback::Impact(Impact::Medium), cx))
                        .item(self.row("Heavy impact", "A long press lands", Feedback::Impact(Impact::Heavy), cx))
                        .item(self.row("Soft impact", "A light tick", Feedback::Impact(Impact::Soft), cx))
                        .item(self.row("Rigid impact", "A short, hard knock", Feedback::Impact(Impact::Rigid), cx)),
                )
                .group(
                    ListGroup::new()
                        .item(self.row("Selection", "A picker or slider moved a step", Feedback::Selection, cx))
                        .item(self.row("Toggle on", "A switch turned on", Feedback::Toggle(true), cx))
                        .item(self.row("Toggle off", "A switch turned off", Feedback::Toggle(false), cx))
                        .item(self.row("Threshold", "A swipe reached the point where it acts", Feedback::Threshold(true), cx)),
                )
                .group(
                    ListGroup::new()
                        .item(self.row("Success", "A payment went through", Feedback::Notification(Notification::Success), cx))
                        .item(self.row("Warning", "Almost out of storage", Feedback::Notification(Notification::Warning), cx))
                        .item(self.row("Error", "The PIN was wrong", Feedback::Notification(Notification::Error), cx)),
                )
                .group(
                    ListGroup::new().item(
                        ListItem::new("enabled", "Haptics")
                            .supporting("Off, nothing in the app vibrates")
                            .trailing(Switch::new("enabled-switch", haptics::enabled(cx)).on_toggle(set_enabled)),
                    ),
                ),
        )
    }
}
