//! UIKit's feedback generators behind `crate::ui::haptics`, so the iOS set's switches, segments,
//! steppers, swipe rows, sheets and the QR scanner play the Taptic Engine as UIKit does. Install it
//! once at startup:
//!
//! ```ignore
//! crate::ui::haptics::init(crate::ios::haptics::Taptic, cx);
//! ```
//!
//! The generators are in a small Swift file, `HyuskuiHaptics.swift`, that your build.rs compiles
//! with swiftc and links. See /docs/ios/haptics for the Swift file and the build.rs lines.
#![cfg(target_os = "ios")]

use gpui::App;

use crate::ui::haptics::{Feedback, Haptics, Impact, Notification};

unsafe extern "C" {
    fn hyuskui_haptics_play(kind: i32, style: i32);
}

/// Plays haptics with UIImpactFeedbackGenerator, UISelectionFeedbackGenerator and
/// UINotificationFeedbackGenerator.
#[derive(Clone, Copy, Default)]
pub struct Taptic;

impl Haptics for Taptic {
    fn play(&self, feedback: Feedback, _cx: &mut App) {
        let impact = |style: Impact| match style {
            Impact::Light => 0,
            Impact::Medium => 1,
            Impact::Heavy => 2,
            Impact::Soft => 3,
            Impact::Rigid => 4,
        };
        let (kind, style) = match feedback {
            Feedback::Impact(style) => (0, impact(style)),
            Feedback::Selection => (1, 0),
            Feedback::Notification(Notification::Success) => (2, 0),
            Feedback::Notification(Notification::Warning) => (2, 1),
            Feedback::Notification(Notification::Error) => (2, 2),
            // UISwitch plays a light impact both ways.
            Feedback::Toggle(_) => (0, impact(Impact::Light)),
            // Mail's full swipe: a firm bump on the way in, a lighter one backing out.
            Feedback::Threshold(true) => (0, impact(Impact::Medium)),
            Feedback::Threshold(false) => (0, impact(Impact::Light)),
        };
        unsafe { hyuskui_haptics_play(kind, style) }
    }
}
