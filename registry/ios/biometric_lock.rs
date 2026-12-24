//! An iOS lock screen that unlocks with Face ID or Touch ID: the sensor's glyph, a title and a
//! line of explanation, Unlock with Face ID at the bottom and Use Passcode under it. It says what
//! went wrong in words a person can act on: not recognized, locked out after too many tries,
//! biometrics not set up, or the saved item invalidated because Face ID changed.
//!
//! The lock draws; it doesn't read anything itself. Wire its Unlock to
//! `crate::ui::secure_storage::get` on an item stored with `Protection::Biometrics`, so the
//! Keychain only hands the secret over after the match, and pass back the error it returns. iOS
//! draws the real Face ID sheet; with [`BiometricLock::demo_prompt`] (the browser previews) a
//! drawn one stands in while a demo vault answers.

use std::rc::Rc;

use gpui::{App, ElementId, FontWeight, Hsla, SharedString, Window, div, prelude::*, px};

use crate::icons::icon;
use crate::ios::activity_indicator::ActivityIndicator;
use crate::ios::button::{Button, ButtonSize, ButtonStyle};
use crate::ios::kit::{is_dark, safe_area, system, text};
use crate::theme::ActiveTheme;
use crate::ui::secure_storage::{Availability, Biometry, SecureError};

/// SF Symbols' `faceid`, `touchid` and `lock.fill`, as paths.
pub const FACE_ID: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none" stroke="black" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"><path d="M6 20V14C6 9.58 9.58 6 14 6H20"/><path d="M44 6H50C54.42 6 58 9.58 58 14V20"/><path d="M58 44V50C58 54.42 54.42 58 50 58H44"/><path d="M20 58H14C9.58 58 6 54.42 6 50V44"/><path d="M22 23V27"/><path d="M42 23V27"/><path d="M32 23V35C32 36.66 30.66 38 29 38H28"/><path d="M23 44C25.5 46.5 28.6 47.8 32 47.8C35.4 47.8 38.5 46.5 41 44"/></svg>"#;
pub const TOUCH_ID: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none" stroke="black" stroke-width="3.2" stroke-linecap="round"><path d="M16.5 13.5C20.8 9.4 26.2 7 32 7C44.7 7 55 17.7 55 31V34"/><path d="M9 28.5C9.7 24.4 11.3 20.6 13.6 17.4"/><path d="M9 36V33"/><path d="M17 50C15.2 45.6 15 40 15 33C15 22.8 22.6 15 32 15C41.4 15 49 22.8 49 33C49 37.5 48.6 41.6 48 44.5"/><path d="M23 54.5C21.4 49.4 21 44 21 33C21 26.6 26 21.5 32 21.5C38 21.5 43 26.6 43 33C43 41 42 47.5 39.5 53"/><path d="M29.5 57C27.8 51 27 44 27 33C27 30.2 29.2 28 32 28C34.8 28 37 30.2 37 33C37 42.5 36 50 33.5 56.5"/><path d="M32 34C32 42 31.6 48 30.5 52"/></svg>"#;
pub const LOCK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 56 56"><path fill="black" d="M17.5 24V17.5C17.5 11.7 22.2 7 28 7C33.8 7 38.5 11.7 38.5 17.5V24H40.5C43 24 44.5 25.5 44.5 28.2V45.3C44.5 48 43 49.5 40.5 49.5H15.5C13 49.5 11.5 48 11.5 45.3V28.2C11.5 25.5 13 24 15.5 24H17.5ZM21.5 24H34.5V17.3C34.5 13.6 31.7 10.8 28 10.8C24.3 10.8 21.5 13.6 21.5 17.3V24Z"/></svg>"#;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct BiometricLock {
    id: ElementId,
    title: SharedString,
    message: SharedString,
    availability: Availability,
    error: Option<SecureError>,
    busy: bool,
    demo_prompt: bool,
    on_unlock: Option<Handler>,
    on_passcode: Option<Handler>,
}

impl BiometricLock {
    /// A lock for a device with `availability`, as `crate::ui::secure_storage::availability`
    /// reports it.
    pub fn new(id: impl Into<ElementId>, availability: Availability) -> Self {
        Self {
            id: id.into(),
            title: "Locked".into(),
            message: SharedString::default(),
            availability,
            error: None,
            busy: false,
            demo_prompt: false,
            on_unlock: None,
            on_passcode: None,
        }
    }

    /// "Wallet Locked", for example.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The line under the title while nothing has gone wrong. Defaults to "Unlock with Face ID to
    /// continue."
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }

    /// What the last unlock returned. Cancelled shows nothing: the person chose to stop.
    pub fn error(mut self, error: Option<SecureError>) -> Self {
        self.error = error.filter(|e| *e != SecureError::Cancelled);
        self
    }

    /// While the system prompt is up: the buttons wait.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Draws a Face ID sheet while busy, where iOS would draw its own: for previews running on a
    /// demo vault.
    pub fn demo_prompt(mut self, demo: bool) -> Self {
        self.demo_prompt = demo;
        self
    }

    pub fn on_unlock(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_unlock = Some(Rc::new(handler));
        self
    }

    /// Adds Use Passcode, for an item stored with `Protection::BiometricsOrPasscode`. It becomes
    /// the main button when biometrics are locked out or not set up.
    pub fn on_passcode(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_passcode = Some(Rc::new(handler));
        self
    }
}

/// The glyph for a sensor: Face ID, or Touch ID's fingerprint.
pub fn biometry_icon(biometry: Option<Biometry>) -> &'static [u8] {
    match biometry {
        Some(Biometry::TouchId | Biometry::Fingerprint) => TOUCH_ID,
        Some(_) => FACE_ID,
        None => LOCK,
    }
}

/// What to tell the person, and whether it's a problem (red) rather than a hint.
fn notice(lock: &BiometricLock, name: &str) -> (SharedString, bool) {
    if let Some(error) = &lock.error {
        let text: SharedString = match error {
            SecureError::Failed => format!("{name} didn't recognize you. Try again.").into(),
            SecureError::LockedOut => {
                format!("{name} is locked after too many attempts. Enter your passcode to turn it back on.").into()
            }
            SecureError::NotEnrolled => {
                format!("{name} isn't set up. Turn it on in Settings, under {name} & Passcode.").into()
            }
            SecureError::PasscodeNotSet => "Set a passcode in Settings to protect this.".into(),
            SecureError::Invalidated => {
                format!("{name} changed on this iPhone, so the saved item was removed. Sign in again to save it.")
                    .into()
            }
            other => other.to_string().into(),
        };
        return (text, true);
    }
    match lock.availability {
        Availability::NotEnrolled(_) => (format!("{name} isn't set up on this iPhone.").into(), true),
        Availability::LockedOut(_) => (format!("{name} is locked. Enter your passcode to unlock.").into(), true),
        Availability::None | Availability::PasscodeOnly if lock.on_passcode.is_none() => {
            ("This iPhone can't unlock with Face ID or Touch ID.".into(), true)
        }
        _ if !lock.message.is_empty() => (lock.message.clone(), false),
        _ => (format!("Unlock with {name} to continue.").into(), false),
    }
}

impl RenderOnce for BiometricLock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let insets = safe_area(window, cx);
        let biometry = self.availability.biometry();
        let name = biometry.map_or("Face ID", Biometry::label);
        let (line, problem) = notice(&self, name);
        let blue = system::blue();
        let red = system::red();

        // Without biometrics to use, the passcode is the way in.
        let can_biometric = matches!(self.availability, Availability::Ready(_))
            && !matches!(self.error, Some(SecureError::LockedOut | SecureError::NotEnrolled));
        let passcode_first = !can_biometric && self.on_passcode.is_some();
        let invalidated = self.error == Some(SecureError::Invalidated);

        let unlock = self.on_unlock.clone();
        let passcode = self.on_passcode.clone();
        let run = |handler: Option<Handler>| {
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                if let Some(handler) = handler.as_ref() {
                    handler(window, cx);
                }
            }
        };

        let main: Option<Button> = if invalidated {
            None
        } else if passcode_first {
            Some(Button::new("lock-passcode-main", "Use Passcode").on_click(run(passcode.clone())))
        } else if can_biometric {
            Some(
                Button::new("lock-unlock", format!("Unlock with {name}"))
                    .icon(biometry_icon(biometry))
                    .on_click(run(unlock.clone())),
            )
        } else {
            None
        };
        let secondary = (!passcode_first && can_biometric && !invalidated)
            .then_some(passcode.clone())
            .flatten()
            .map(|handler| {
                Button::new("lock-passcode", "Use Passcode")
                    .style(ButtonStyle::Plain)
                    .on_click(run(Some(handler)))
            });

        let glyph = div()
            .id("lock-glyph")
            .size(px(88.0))
            .flex()
            .items_center()
            .justify_center()
            .child(
                icon(biometry_icon(biometry.filter(|_| !invalidated)))
                    .size(px(if biometry.is_some() && !invalidated { 72.0 } else { 56.0 }))
                    .text_color(if problem { theme.muted_foreground } else { blue }),
            )
            .when(can_biometric && !self.busy, |this| {
                let unlock = unlock.clone();
                this.cursor_pointer().active(|s| s.opacity(0.5)).on_click(run(unlock))
            });

        let mut page = div()
            .id(self.id)
            .relative()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .pt(insets.top)
            .pb(insets.bottom + px(16.0))
            .px(px(24.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(12.0))
                    .child(glyph)
                    .child(
                        div()
                            .pt(px(8.0))
                            .text_size(px(28.0))
                            .font_weight(FontWeight::BOLD)
                            .text_center()
                            .child(self.title.clone()),
                    )
                    .child(
                        div()
                            .max_w(px(300.0))
                            .text_size(px(text::BODY))
                            .line_height(px(22.0))
                            .text_center()
                            .text_color(if problem { red } else { theme.muted_foreground })
                            .child(line),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .when(self.busy, |this| {
                        this.child(
                            div()
                                .h(px(50.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(ActivityIndicator::new()),
                        )
                    })
                    .when(!self.busy, |this| {
                        this.children(main.map(|b| b.size(ButtonSize::Large).full_width(true)))
                            .children(secondary.map(|b| b.size(ButtonSize::Large).full_width(true)))
                    }),
            );

        if self.busy && self.demo_prompt {
            page = page.child(demo_sheet(biometry, is_dark(&theme)));
        }
        page
    }
}

/// The rounded square iOS shows over the app while Face ID looks.
fn demo_sheet(biometry: Option<Biometry>, dark: bool) -> impl IntoElement {
    let (fill, ink): (Hsla, Hsla) = if dark {
        (gpui::rgb(0x2c2c2e).into(), gpui::white())
    } else {
        (gpui::rgb(0xf2f2f7).into(), gpui::black())
    };
    div().absolute().inset_0().flex().items_center().justify_center().child(
        div()
            .size(px(160.0))
            .rounded(px(32.0))
            .bg(fill.opacity(0.96))
            .shadow_lg()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(14.0))
            .child(
                icon(biometry_icon(biometry.or(Some(Biometry::FaceId))))
                    .size(px(64.0))
                    .text_color(ink),
            )
            .child(
                div()
                    .text_size(px(text::SUBHEADLINE))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ink)
                    .child(biometry.map_or("Face ID", Biometry::label)),
            ),
    )
}
