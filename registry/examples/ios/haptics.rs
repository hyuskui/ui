//! Haptics
//!
//! Tap a row to feel it: the five impacts, a selection tick and the three notifications, as UIKit's
//! feedback generators play them. Turn Haptics off to silence the whole app, as a setting would.
//! The browser and the Simulator have no Taptic Engine, so there they play nothing.
//! @order 18

use gpui::{div, prelude::*, px, Context, SharedString, Window};

use crate::ios::kit::{grouped_background, safe_area};
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::switch::Switch;
use crate::theme::ActiveTheme;
use crate::ui::haptics::{self, Feedback, Impact, Notification};

#[derive(Default)]
pub struct HapticsDemo {
    played: Option<SharedString>,
}

impl HapticsDemo {
    fn row(&self, id: &'static str, title: &'static str, subtitle: &'static str, feedback: Feedback, cx: &mut Context<Self>) -> ListRow {
        let played = self.played.as_ref().is_some_and(|p| p == title);
        ListRow::new(id, title)
            .subtitle(subtitle)
            .when(played, |row| row.value("Played"))
            .on_click(cx.listener(move |this, _, _, cx| {
                haptics::play(feedback, cx);
                this.played = Some(title.into());
                cx.notify();
            }))
    }
}

impl Render for HapticsDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let impacts = ListSection::new()
            .row(self.row("light", "Light impact", "A small piece clicks into place", Feedback::Impact(Impact::Light), cx))
            .row(self.row("medium", "Medium impact", "A card snaps to a slot", Feedback::Impact(Impact::Medium), cx))
            .row(self.row("heavy", "Heavy impact", "Something large lands", Feedback::Impact(Impact::Heavy), cx))
            .row(self.row("soft", "Soft impact", "A cushioned, spread-out bump", Feedback::Impact(Impact::Soft), cx))
            .row(self.row("rigid", "Rigid impact", "A short, hard knock", Feedback::Impact(Impact::Rigid), cx));
        let selection = ListSection::new()
            .footer("The tick a picker wheel, segmented control or stepper plays as the value changes.")
            .row(self.row("selection", "Selection", "A value changed", Feedback::Selection, cx));
        let notifications = ListSection::new()
            .row(self.row("success", "Success", "A payment went through", Feedback::Notification(Notification::Success), cx))
            .row(self.row("warning", "Warning", "Almost out of storage", Feedback::Notification(Notification::Warning), cx))
            .row(self.row("error", "Error", "The passcode was wrong", Feedback::Notification(Notification::Error), cx));
        let setting = ListSection::new()
            .footer("Off, nothing in the app plays haptics, including switches and swipe rows.")
            .row(ListRow::new("enabled", "Haptics").trailing(Switch::new("enabled", haptics::enabled(cx)).on_toggle(cx.listener(
                |_, on: &bool, _, cx| {
                    // The switch plays its own tap before this turns haptics off.
                    haptics::set_enabled(*on, cx);
                    cx.notify();
                },
            ))));

        div()
            .id("haptics-demo")
            .size_full()
            .overflow_y_scroll()
            .bg(grouped_background(cx.theme()))
            .text_color(cx.theme().foreground)
            .pt(safe_area(window, cx).top)
            .child(List::new().section(impacts).section(selection).section(notifications).section(setting))
            .child(div().h(px(32.0)))
    }
}
