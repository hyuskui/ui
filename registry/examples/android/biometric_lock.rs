//! Biometric Lock
//!
//! Save a recovery phrase with the Android Keystore behind your fingerprint, then read it back:
//! the Keystore only unwraps it after a match. Delete it to start again. In the browser a demo
//! vault stands in for the Keystore and answers every prompt with a match.
//! @order 16

use gpui::{Context, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::android::biometric_lock::{BiometricLock, FINGERPRINT};
use crate::android::kit::{Colors, TypeScale, colors, safe_area, text, text_button};
use crate::icons::icon;
use crate::ui::secure_storage::{self, Availability, Protection, SecureError};

const KEY: &str = "demo.recovery-phrase";
const PHRASE: &str = "orbit velvet canyon mirror tackle ember ripple lunar harbor quiet saddle frost";

#[derive(Clone, PartialEq)]
enum Stage {
    Checking,
    Empty,
    Locked,
    Unlocked(SharedString),
}

pub struct AndroidBiometricLockDemo {
    stage: Stage,
    busy: bool,
    error: Option<SecureError>,
}

impl Default for AndroidBiometricLockDemo {
    fn default() -> Self {
        Self {
            stage: Stage::Checking,
            busy: false,
            error: None,
        }
    }
}

impl AndroidBiometricLockDemo {
    fn check(&mut self, cx: &mut Context<Self>) {
        let contains = secure_storage::contains(KEY, cx);
        cx.spawn(async move |this, cx| {
            let saved = contains.await.unwrap_or(false);
            this.update(cx, |this, cx| {
                this.busy = false;
                this.stage = if saved { Stage::Locked } else { Stage::Empty };
                cx.notify();
            })
        })
        .detach();
    }

    pub fn save(&mut self, cx: &mut Context<Self>) {
        self.busy = true;
        self.error = None;
        let save = secure_storage::set_string(KEY, PHRASE, Protection::Biometrics, cx);
        cx.spawn(async move |this, cx| {
            let result = save.await;
            this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(()) => this.stage = Stage::Locked,
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            })
        })
        .detach();
        cx.notify();
    }

    pub fn unlock(&mut self, cx: &mut Context<Self>) {
        self.busy = true;
        self.error = None;
        let read = secure_storage::get_string(KEY, "Unlock your recovery phrase", cx);
        cx.spawn(async move |this, cx| {
            let result = read.await;
            this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(Some(phrase)) => this.stage = Stage::Unlocked(phrase.into()),
                    Ok(None) => this.stage = Stage::Empty,
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            })
        })
        .detach();
        cx.notify();
    }

    pub fn delete(&mut self, cx: &mut Context<Self>) {
        let delete = secure_storage::delete(KEY, cx);
        cx.spawn(async move |this, cx| {
            delete.await.ok();
            this.update(cx, |this, cx| {
                this.stage = Stage::Empty;
                this.error = None;
                cx.notify();
            })
        })
        .detach();
    }
}

/// The phrase in a Material filled card.
fn phrase_card(phrase: SharedString, c: &Colors) -> impl IntoElement {
    div()
        .p(px(16.0))
        .rounded(px(12.0))
        .bg(c.surface_container_highest)
        .font_family("Geist Mono")
        .type_scale(text::BODY_LARGE)
        .line_height(px(26.0))
        .child(phrase)
}

impl Render for AndroidBiometricLockDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = colors(cx);
        if self.stage == Stage::Checking {
            if !self.busy {
                self.busy = true;
                self.check(cx);
            }
            return div().size_full().bg(c.surface).into_any_element();
        }
        let availability = secure_storage::availability(cx);
        let demo = secure_storage::vault(cx).name() == "the demo vault";
        let insets = safe_area(window, cx);

        match self.stage.clone() {
            Stage::Locked | Stage::Checking => {
                let unlock = cx.listener(|this, _: &(), _, cx| this.unlock(cx));
                BiometricLock::new("wallet-lock", availability)
                    .title("Wallet locked")
                    .message("Use your fingerprint to see your recovery phrase.")
                    .busy(self.busy)
                    .demo_prompt(demo)
                    .error(self.error.clone())
                    .on_unlock(move |window, cx| unlock(&(), window, cx))
                    .into_any_element()
            }
            Stage::Empty => {
                let save = cx.listener(|this, _: &(), _, cx| this.save(cx));
                let ready = matches!(availability, Availability::Ready(_));
                let note: SharedString = match &self.error {
                    Some(error) => error.to_string().into(),
                    None if !ready => {
                        "Add a fingerprint in Settings > Security & privacy to protect your phrase.".into()
                    }
                    None => {
                        "Only a fingerprint enrolled on this phone can unlock it. It never leaves this phone.".into()
                    }
                };
                let problem = self.error.is_some() || !ready;
                let can_save = ready && !self.busy;
                div()
                    .size_full()
                    .bg(c.surface)
                    .text_color(c.on_surface)
                    .font_family(text::FONT)
                    .pt(insets.top + px(24.0))
                    .pb(insets.bottom + px(24.0))
                    .px(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        div()
                            .px(px(8.0))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(div().type_scale(text::HEADLINE_MEDIUM).child("Recovery phrase"))
                            .child(
                                div()
                                    .type_scale(text::BODY_LARGE)
                                    .text_color(c.on_surface_variant)
                                    .child("Save it behind your fingerprint before you leave this screen."),
                            ),
                    )
                    .child(phrase_card(PHRASE.into(), &c))
                    .child(
                        div()
                            .px(px(8.0))
                            .type_scale(text::BODY_MEDIUM)
                            .text_color(if problem { c.error } else { c.on_surface_variant })
                            .child(note),
                    )
                    .child(div().flex_1())
                    .child(
                        div().flex().justify_center().child(
                            div()
                                .id("save")
                                .h(px(56.0))
                                .px(px(24.0))
                                .rounded_full()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .type_scale(text::TITLE_MEDIUM)
                                .font_weight(FontWeight::MEDIUM)
                                .bg(if can_save {
                                    c.primary
                                } else {
                                    c.on_surface.opacity(0.10)
                                })
                                .text_color(if can_save {
                                    c.on_primary
                                } else {
                                    c.on_surface.opacity(0.38)
                                })
                                .child(icon(FINGERPRINT).size(px(24.0)).text_color(if can_save {
                                    c.on_primary
                                } else {
                                    c.on_surface.opacity(0.38)
                                }))
                                .child("Save with fingerprint")
                                .when(can_save, |this| {
                                    this.cursor_pointer()
                                        .hover(|s| s.bg(Colors::layered(c.primary, c.on_primary, 0.08)))
                                        .on_click(move |_, window, cx| save(&(), window, cx))
                                }),
                        ),
                    )
                    .into_any_element()
            }
            Stage::Unlocked(phrase) => {
                let lock = cx.listener(|this, _: &(), _, cx| {
                    this.stage = Stage::Locked;
                    cx.notify();
                });
                let delete = cx.listener(|this, _: &(), _, cx| this.delete(cx));
                div()
                    .size_full()
                    .bg(c.surface)
                    .text_color(c.on_surface)
                    .font_family(text::FONT)
                    .pt(insets.top + px(24.0))
                    .pb(insets.bottom + px(24.0))
                    .px(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        div()
                            .px(px(8.0))
                            .type_scale(text::HEADLINE_MEDIUM)
                            .child("Recovery phrase"),
                    )
                    .child(phrase_card(phrase, &c))
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            .gap(px(8.0))
                            .child(text_button("delete", "Delete phrase", c.error, move |w, cx| {
                                delete(&(), w, cx)
                            }))
                            .child(
                                div()
                                    .id("lock")
                                    .h(px(40.0))
                                    .my(px(4.0))
                                    .px(px(24.0))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .bg(c.secondary_container)
                                    .text_color(c.on_secondary_container)
                                    .type_scale(text::LABEL_LARGE)
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Lock")
                                    .on_click(move |_, w, cx| lock(&(), w, cx)),
                            ),
                    )
                    .into_any_element()
            }
        }
    }
}
