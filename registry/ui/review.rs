//! Review: asks the platform to show its in-app rating prompt (StoreKit's on iOS, the Google Play
//! In-App Review card on Android), so people can rate the app without leaving it.
//!
//! Install a backend once at startup with [`init`], then ask at a good moment:
//!
//! ```ignore
//! crate::ui::review::init(crate::ios::review::StoreReview, cx); // or android::review::PlayReview
//! crate::ui::review::request_review(cx).detach();
//! ```
//!
//! The platform decides whether anything appears, and never says whether it did or what the
//! person chose:
//!
//! - iOS shows the prompt at most three times in 365 days per app, and not at all if the person
//!   turned In-App Ratings & Reviews off. Development builds show it every time and can't submit;
//!   TestFlight builds never show it.
//! - Google Play has its own quota, which it doesn't publish, and shows nothing to apps it didn't
//!   install, such as a sideloaded or emulator build.
//!
//! So ask after something went well (a finished task, a few good sessions), never from a button
//! that promises a review: the button may do nothing. To give people a way to review on demand,
//! open the store page instead.

use std::rc::Rc;

use gpui::{App, Global, SharedString, Task};

#[derive(Clone, Debug, PartialEq)]
pub enum ReviewError {
    /// No review prompt in this build, or the store isn't on this device.
    Unavailable(SharedString),
    /// The store couldn't start the prompt.
    Failed(SharedString),
}

impl std::fmt::Display for ReviewError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReviewError::Unavailable(reason) | ReviewError::Failed(reason) => f.write_str(reason),
        }
    }
}

/// Asks one platform's store for its review prompt.
pub trait Reviewer: 'static {
    /// Resolves once the store has finished with the request. `Ok` means the store was asked,
    /// not that a prompt appeared.
    fn request_review(&self, cx: &mut App) -> Task<Result<(), ReviewError>>;
}

struct Installed(Rc<dyn Reviewer>);

impl Global for Installed {}

/// Installs the review backend, once at startup.
pub fn init(backend: impl Reviewer, cx: &mut App) {
    cx.set_global(Installed(Rc::new(backend)));
}

/// Asks the store for its review prompt. It may show nothing; see the module docs.
pub fn request_review(cx: &mut App) -> Task<Result<(), ReviewError>> {
    match cx.try_global::<Installed>().map(|installed| installed.0.clone()) {
        Some(backend) => backend.request_review(cx),
        None => Task::ready(Err(ReviewError::Unavailable("Reviews aren't set up in this app.".into()))),
    }
}
