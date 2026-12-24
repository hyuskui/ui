//! StoreKit's in-app review prompt behind `crate::ui::review`. Install it once at startup:
//!
//! ```ignore
//! crate::ui::review::init(crate::ios::review::StoreReview, cx);
//! ```
//!
//! On iOS 16 and later it calls `AppStore.requestReview(in:)` with the active window scene, and
//! `SKStoreReviewController.requestReview(in:)` before that, through a small Swift file,
//! `HyuskuiReview.swift`, that your build.rs compiles with swiftc and links. iOS shows the prompt
//! at most three times in 365 days and may show nothing; see /docs/ios/review.
#![cfg(target_os = "ios")]

use gpui::{App, Task};

use crate::ui::review::{ReviewError, Reviewer};

unsafe extern "C" {
    fn hyuskui_review_request() -> bool;
}

/// Asks StoreKit for its rating prompt.
#[derive(Clone, Copy, Default)]
pub struct StoreReview;

impl Reviewer for StoreReview {
    fn request_review(&self, _cx: &mut App) -> Task<Result<(), ReviewError>> {
        // StoreKit takes the request and answers nothing more, so this resolves at once.
        Task::ready(if unsafe { hyuskui_review_request() } {
            Ok(())
        } else {
            Err(ReviewError::Unavailable("The app has no active window to show the prompt in.".into()))
        })
    }
}
