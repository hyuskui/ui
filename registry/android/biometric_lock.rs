//! A Material 3 lock screen that unlocks with a fingerprint (or face, or the screen lock): a
//! tonal disc with the sensor's symbol, a headline and a line of explanation, Unlock at the
//! bottom and Use PIN beside it. It says what went wrong in words a person can act on: not
//! recognized, locked out after too many tries, no fingerprint enrolled, or the saved item
//! invalidated because the enrolled fingerprints changed.
//!
//! The lock draws; it doesn't read anything itself. Wire its Unlock to
//! `crate::ui::secure_storage::get` on an item stored with `Protection::Biometrics`, so the
//! Keystore only unwraps the secret after the match, and pass back the error it returns. Android
//! draws the real BiometricPrompt; with [`BiometricLock::demo_prompt`] (the browser previews) a
//! drawn one stands in while a demo vault answers.

use std::rc::Rc;

use gpui::{App, ElementId, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::android::kit::{Colors, TypeScale, colors, safe_area, shape, text, text_button};
use crate::icons::icon;
use crate::ui::secure_storage::{Availability, Biometry, SecureError};

/// Material Symbols' `fingerprint`, `face` and `lock`.
pub const FINGERPRINT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -960 960 960"><path fill="black" d="M481-781q106 0 200 45.5T838-604q7 9 4.5 16t-8.5 12q-6 5-14 4.5t-14-8.5q-55-78-141.5-119.5T481-741q-97 0-182 41.5T158-580q-6 9-14 10t-14-4q-7-5-8.5-12.5T126-602q62-85 155.5-132T481-781Zm0 94q135 0 232 90t97 223q0 50-35.5 83.5T688-257q-51 0-87.5-33.5T564-374q0-33-24.5-55.5T481-452q-34 0-58.5 22.5T398-374q0 97 57.5 162T604-121q9 3 12 10t1 15q-2 7-8 12t-15 3q-104-26-170-103.5T358-374q0-50 36-84t87-34q51 0 87 34t36 84q0 33 25 55.5t59 22.5q34 0 58-22.5t24-55.5q0-116-85-195t-203-79q-118 0-203 79t-85 194q0 24 4.5 60t21.5 84q3 9-.5 16T208-205q-8 3-15.5-.5T182-217q-15-39-21.5-77.5T154-374q0-133 96.5-223T481-687Zm0-192q64 0 125 15.5T724-819q9 5 10.5 12t-1.5 14q-3 7-10 11t-17-1q-53-27-109.5-41.5T481-839q-58 0-114 13.5T260-783q-8 5-16 2.5T232-791q-4-8-2-14.5t10-11.5q56-30 117-46t124-16Zm0 289q93 0 160 62.5T708-374q0 9-5.5 14.5T688-354q-8 0-14-5.5t-6-14.5q0-75-55.5-125.5T481-550q-76 0-130.5 50.5T296-374q0 81 28 137.5T406-123q6 6 6 14t-6 14q-6 6-14 6t-14-6q-59-62-90.5-126.5T256-374q0-91 66-153.5T481-590Zm-1 196q9 0 14.5 6t5.5 14q0 75 54 123t126 48q6 0 17-1t23-3q9-2 15.5 2.5T744-191q2 8-3 14t-13 8q-18 5-31.5 5.5t-16.5.5q-89 0-154.5-60T460-374q0-8 5.5-14t14.5-6Z"/></svg>"#;
pub const LOCK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -960 960 960"><path fill="black" d="M240-80q-33 0-56.5-23.5T160-160v-400q0-33 23.5-56.5T240-640h40v-80q0-83 58.5-141.5T480-920q83 0 141.5 58.5T680-720v80h40q33 0 56.5 23.5T800-560v400q0 33-23.5 56.5T720-80H240Zm0-80h480v-400H240v400Zm240-120q33 0 56.5-23.5T560-360q0-33-23.5-56.5T480-440q-33 0-56.5 23.5T400-360q0 33 23.5 56.5T480-280ZM360-640h240v-80q0-50-35-85t-85-35q-50 0-85 35t-35 85v80ZM240-160v-400 400Z"/></svg>"#;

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
    /// A lock for a phone with `availability`, as `crate::ui::secure_storage::availability`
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

    /// "Wallet locked", for example. Material writes headlines in sentence case.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The line under the headline while nothing has gone wrong. Defaults to "Use your
    /// fingerprint to continue."
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }

    /// What the last unlock returned. Cancelled shows nothing: the person chose to stop.
    pub fn error(mut self, error: Option<SecureError>) -> Self {
        self.error = error.filter(|e| *e != SecureError::Cancelled);
        self
    }

    /// While BiometricPrompt is up: the buttons wait.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Draws a BiometricPrompt sheet while busy, where Android would draw its own: for previews
    /// running on a demo vault.
    pub fn demo_prompt(mut self, demo: bool) -> Self {
        self.demo_prompt = demo;
        self
    }

    pub fn on_unlock(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_unlock = Some(Rc::new(handler));
        self
    }

    /// Adds Use PIN, for an item stored with `Protection::BiometricsOrPasscode`. It becomes the
    /// main button when biometrics are locked out or not set up.
    pub fn on_passcode(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_passcode = Some(Rc::new(handler));
        self
    }
}

/// What people call the sensor in a sentence: "fingerprint", "face", "biometrics".
fn noun(biometry: Option<Biometry>) -> &'static str {
    match biometry {
        Some(Biometry::Face | Biometry::FaceId) => "face",
        Some(Biometry::Iris | Biometry::OpticId) => "eyes",
        Some(Biometry::Biometrics) | None => "fingerprint or face",
        _ => "fingerprint",
    }
}

fn notice(lock: &BiometricLock, noun: &str) -> (SharedString, bool) {
    if let Some(error) = &lock.error {
        let text: SharedString = match error {
            SecureError::Failed => "Not recognized. Try again.".into(),
            SecureError::LockedOut => "Too many attempts. Unlock your phone with your PIN, then try again.".into(),
            SecureError::NotEnrolled => {
                format!("No {noun} is set up. Add one in Settings > Security & privacy.").into()
            }
            SecureError::PasscodeNotSet => "Set a screen lock in Settings to protect this.".into(),
            SecureError::Invalidated => {
                "Your fingerprints changed, so the saved item was removed. Sign in again to save it.".into()
            }
            other => other.to_string().into(),
        };
        return (text, true);
    }
    match lock.availability {
        Availability::NotEnrolled(_) => (format!("No {noun} is set up on this phone.").into(), true),
        Availability::LockedOut(_) => ("Too many attempts. Use your PIN to unlock.".into(), true),
        Availability::None | Availability::PasscodeOnly if lock.on_passcode.is_none() => {
            ("This phone can't unlock with biometrics.".into(), true)
        }
        _ if !lock.message.is_empty() => (lock.message.clone(), false),
        _ => (format!("Use your {noun} to continue.").into(), false),
    }
}

/// A Material filled button: 56dp, full pill.
fn filled(
    id: &'static str,
    label: SharedString,
    symbol: Option<&'static [u8]>,
    c: &Colors,
    handler: Handler,
) -> impl IntoElement {
    let (fill, ink) = (c.primary, c.on_primary);
    div()
        .id(id)
        .h(px(56.0))
        .px(px(24.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .cursor_pointer()
        .bg(fill)
        .text_color(ink)
        .type_scale(text::TITLE_MEDIUM)
        .font_weight(FontWeight::MEDIUM)
        .hover(|s| s.bg(Colors::layered(fill, ink, 0.08)))
        .active(|s| s.bg(Colors::layered(fill, ink, 0.10)))
        .children(symbol.map(|symbol| icon(symbol).size(px(24.0)).text_color(ink)))
        .child(label)
        .on_click(move |_, window, cx| handler(window, cx))
}

impl RenderOnce for BiometricLock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = colors(cx);
        let insets = safe_area(window, cx);
        let biometry = self.availability.biometry();
        let noun = noun(biometry);
        let (line, problem) = notice(&self, noun);

        let can_biometric = matches!(self.availability, Availability::Ready(_))
            && !matches!(self.error, Some(SecureError::LockedOut | SecureError::NotEnrolled));
        let passcode_first = !can_biometric && self.on_passcode.is_some();
        let invalidated = self.error == Some(SecureError::Invalidated);
        let unlock = self.on_unlock.clone().unwrap_or_else(|| Rc::new(|_, _| {}));
        let passcode = self.on_passcode.clone();

        let disc = div()
            .size(px(96.0))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(if problem {
                c.surface_container_highest
            } else {
                c.primary_container
            })
            .child(
                icon(if can_biometric || biometry.is_some() && !invalidated {
                    FINGERPRINT
                } else {
                    LOCK
                })
                .size(px(48.0))
                .text_color(if problem {
                    c.on_surface_variant
                } else {
                    c.on_primary_container
                }),
            );

        let actions = div()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .min_h(px(112.0))
            .when(!self.busy && !invalidated, |this| {
                if passcode_first {
                    let passcode = passcode.clone().unwrap();
                    this.child(filled("lock-passcode-main", "Use PIN".into(), None, &c, passcode))
                } else if can_biometric {
                    this.child(filled(
                        "lock-unlock",
                        "Unlock".into(),
                        Some(FINGERPRINT),
                        &c,
                        unlock.clone(),
                    ))
                    .children(passcode.clone().map(|passcode| {
                        text_button("lock-passcode", "Use PIN", c.primary, move |window, cx| {
                            passcode(window, cx)
                        })
                    }))
                } else {
                    this
                }
            });

        let mut page = div()
            .id(self.id)
            .relative()
            .size_full()
            .bg(c.surface)
            .text_color(c.on_surface)
            .font_family(text::FONT)
            .pt(insets.top)
            .pb(insets.bottom + px(24.0))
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
                    .gap(px(16.0))
                    .child(disc)
                    .child(
                        div()
                            .pt(px(8.0))
                            .type_scale(text::HEADLINE_SMALL)
                            .text_center()
                            .child(self.title.clone()),
                    )
                    .child(
                        div()
                            .max_w(px(320.0))
                            .type_scale(text::BODY_LARGE)
                            .text_center()
                            .text_color(if problem { c.error } else { c.on_surface_variant })
                            .child(line),
                    ),
            )
            .child(actions);

        if self.busy && self.demo_prompt {
            page = page.child(demo_sheet(&self.title, noun, &c));
        }
        page
    }
}

/// BiometricPrompt's sheet, as Android draws it over the app.
fn demo_sheet(title: &SharedString, noun: &str, c: &Colors) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .bg(gpui::black().opacity(0.32))
        .flex()
        .flex_col()
        .justify_end()
        .child(
            div()
                .mx(px(8.0))
                .mb(px(8.0))
                .rounded(px(shape::SHEET_RADIUS))
                .bg(c.surface_container_high)
                .pt(px(32.0))
                .pb(px(16.0))
                .px(px(24.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .type_scale(text::HEADLINE_SMALL)
                        .text_color(c.on_surface)
                        .child(title.clone()),
                )
                .child(
                    div()
                        .type_scale(text::BODY_MEDIUM)
                        .text_color(c.on_surface_variant)
                        .child(format!("Use your {noun} to continue")),
                )
                .child(
                    div()
                        .my(px(28.0))
                        .size(px(64.0))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(c.primary_container)
                        .child(icon(FINGERPRINT).size(px(36.0)).text_color(c.on_primary_container)),
                )
                .child(
                    div()
                        .type_scale(text::BODY_MEDIUM)
                        .text_color(c.on_surface_variant)
                        .child("Touch the fingerprint sensor"),
                )
                .child(div().w_full().pt(px(16.0)).flex().justify_start().child(text_button(
                    "lock-demo-cancel",
                    "Cancel",
                    c.primary,
                    |_, _| {},
                ))),
        )
}
