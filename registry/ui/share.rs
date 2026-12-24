//! Share: hands text and a link to the system share sheet (UIActivityViewController on iOS, the
//! Android Sharesheet), so the person picks where they go: Messages, Mail, a chat app, Copy.
//!
//! Install a backend once at startup with [`init`], then share from a button:
//!
//! ```ignore
//! crate::ui::share::init(crate::ios::share::ActivitySheet, cx); // or android::share::Sharesheet
//!
//! let item = Share::url("https://hyuskui.com").text("GPUI components").subject("hyuskui");
//! crate::ui::share::share(item, cx).detach();
//! ```
//!
//! Until a backend is installed, [`share`] answers [`ShareError::Unavailable`], so a desktop or
//! web build can hide its Share button with [`available`].

use std::rc::Rc;

use gpui::{App, Bounds, Global, Pixels, SharedString, Task};

/// What to share. Give text, a URL or both; apps that take one (a browser, Copy Link) use the URL,
/// and apps that take text get the text with the URL after it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Share {
    pub text: Option<SharedString>,
    pub url: Option<SharedString>,
    /// The subject line when the person shares to Mail or another app with one.
    pub subject: Option<SharedString>,
    /// Where the Share button is, in window coordinates. On iPad the sheet is a popover that
    /// points at it; without one it points at the middle of the window. Phones ignore it.
    pub anchor: Option<Bounds<Pixels>>,
}

impl Share {
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn url(url: impl Into<SharedString>) -> Self {
        Self { url: Some(url.into()), ..Self::default() }
    }

    /// Shares only text, with no link.
    pub fn message(text: impl Into<SharedString>) -> Self {
        Self { text: Some(text.into()), ..Self::default() }
    }

    pub fn subject(mut self, subject: impl Into<SharedString>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    pub fn anchor(mut self, bounds: Bounds<Pixels>) -> Self {
        self.anchor = Some(bounds);
        self
    }

    fn is_empty(&self) -> bool {
        self.text.as_ref().is_none_or(|t| t.is_empty()) && self.url.as_ref().is_none_or(|u| u.is_empty())
    }
}

/// How the share sheet closed.
#[derive(Clone, Debug, PartialEq)]
pub enum ShareOutcome {
    /// The person picked a destination. `to` names it when the platform says: an iOS activity
    /// type such as `com.apple.UIKit.activity.Mail`, or the Android package that was chosen.
    /// On iOS this means the share finished; on Android, that the app was opened with it.
    Shared { to: Option<SharedString> },
    /// Closed without sharing (iOS says so).
    Dismissed,
    /// The sheet closed without the platform naming a destination. On Android that's a
    /// dismissal or one of the sheet's own actions, such as Copy or Nearby Share: Android
    /// doesn't tell them apart.
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ShareError {
    /// No share sheet in this build, or nothing to share.
    Unavailable(SharedString),
    /// The sheet couldn't open.
    Failed(SharedString),
}

impl std::fmt::Display for ShareError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShareError::Unavailable(reason) | ShareError::Failed(reason) => f.write_str(reason),
        }
    }
}

/// Opens one platform's share sheet.
pub trait Sharer: 'static {
    fn share(&self, item: Share, cx: &mut App) -> Task<Result<ShareOutcome, ShareError>>;
}

struct Installed(Rc<dyn Sharer>);

impl Global for Installed {}

/// Installs the share sheet backend, once at startup.
pub fn init(backend: impl Sharer, cx: &mut App) {
    cx.set_global(Installed(Rc::new(backend)));
}

/// Whether this build has a share sheet.
pub fn available(cx: &App) -> bool {
    cx.has_global::<Installed>()
}

/// Opens the share sheet and resolves when it closes.
pub fn share(item: Share, cx: &mut App) -> Task<Result<ShareOutcome, ShareError>> {
    if item.is_empty() {
        return Task::ready(Err(ShareError::Unavailable("There's nothing to share.".into())));
    }
    match cx.try_global::<Installed>().map(|installed| installed.0.clone()) {
        Some(backend) => backend.share(item, cx),
        None => Task::ready(Err(ShareError::Unavailable("Sharing isn't set up in this app.".into()))),
    }
}
