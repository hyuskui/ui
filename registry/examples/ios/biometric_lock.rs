//! Biometric Lock
//!
//! Save a recovery phrase to the Keychain behind Face ID, then read it back: the Keychain only
//! hands it over after a match. Delete it to start again. In the browser a demo vault stands in
//! for the Keychain and answers every prompt with a match.
//! @order 18

use gpui::{Context, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::ios::biometric_lock::{BiometricLock, biometry_icon};
use crate::ios::button::{Button, ButtonSize};
use crate::ios::kit::{grouped_background, grouped_surface, safe_area, system, text};
use crate::ios::list::{List, ListRow, ListSection};
use crate::theme::ActiveTheme;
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

pub struct BiometricLockDemo {
    stage: Stage,
    busy: bool,
    error: Option<SecureError>,
}

impl Default for BiometricLockDemo {
    fn default() -> Self {
        Self {
            stage: Stage::Checking,
            busy: false,
            error: None,
        }
    }
}

impl BiometricLockDemo {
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

impl Render for BiometricLockDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.stage == Stage::Checking {
            if !self.busy {
                self.busy = true;
                self.check(cx);
            }
            return div().size_full().bg(cx.theme().background).into_any_element();
        }
        let availability = secure_storage::availability(cx);
        let demo = secure_storage::vault(cx).name() == "the demo vault";
        let name = availability.biometry().map_or("Face ID", |b| b.label());

        match self.stage.clone() {
            Stage::Locked | Stage::Checking => {
                let unlock = cx.listener(|this, _: &(), _, cx| this.unlock(cx));
                BiometricLock::new("wallet-lock", availability)
                    .title("Wallet Locked")
                    .message(format!("Unlock with {name} to see your recovery phrase."))
                    .busy(self.busy)
                    .demo_prompt(demo)
                    .error(self.error.clone())
                    .on_unlock(move |window, cx| unlock(&(), window, cx))
                    .into_any_element()
            }
            Stage::Empty => {
                let save = cx.listener(|this, _: &(), _, cx| this.save(cx));
                let theme = cx.theme().clone();
                let ready = matches!(availability, Availability::Ready(_) | Availability::LockedOut(_));
                let note: SharedString = match &self.error {
                    Some(error) => error.to_string().into(),
                    None if !ready => format!("Set up {name} in Settings to protect your phrase with it.").into(),
                    None => format!("Only {name} on this iPhone can unlock it. It never leaves this device.").into(),
                };
                let problem = self.error.is_some() || !ready;
                div()
                    .size_full()
                    .bg(grouped_background(&theme))
                    .pt(safe_area(window, cx).top + px(24.0))
                    .pb(safe_area(window, cx).bottom + px(16.0))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .px(px(20.0))
                            .pb(px(20.0))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(text::LARGE_TITLE))
                                    .font_weight(FontWeight::BOLD)
                                    .child("Recovery Phrase"),
                            )
                            .child(
                                div()
                                    .text_size(px(text::BODY))
                                    .text_color(theme.muted_foreground)
                                    .child("Save it to the Keychain behind Face ID before you leave this screen."),
                            ),
                    )
                    .child(
                        div()
                            .mx(px(16.0))
                            .p(px(16.0))
                            .rounded(px(10.0))
                            .bg(grouped_surface(&theme))
                            .child(
                                div()
                                    .font_family("Geist Mono")
                                    .text_size(px(text::CALLOUT))
                                    .line_height(px(26.0))
                                    .child(PHRASE),
                            ),
                    )
                    .child(
                        div()
                            .px(px(32.0))
                            .pt(px(8.0))
                            .text_size(px(text::FOOTNOTE))
                            .text_color(if problem { system::red() } else { theme.muted_foreground })
                            .child(note),
                    )
                    .child(div().flex_1())
                    .child(
                        div().px(px(16.0)).child(
                            Button::new("save", format!("Save with {name}"))
                                .icon(biometry_icon(availability.biometry()))
                                .size(ButtonSize::Large)
                                .full_width(true)
                                .disabled(self.busy || !ready)
                                .on_click(move |_, window, cx| save(&(), window, cx)),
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
                    .bg(grouped_background(cx.theme()))
                    .pt(safe_area(window, cx).top + px(24.0))
                    .child(
                        div()
                            .px(px(20.0))
                            .pb(px(20.0))
                            .text_size(px(text::LARGE_TITLE))
                            .font_weight(FontWeight::BOLD)
                            .child("Recovery Phrase"),
                    )
                    .child(
                        List::new()
                            .section(
                                ListSection::new().child(
                                    div()
                                        .p(px(16.0))
                                        .font_family("Geist Mono")
                                        .text_size(px(text::CALLOUT))
                                        .line_height(px(26.0))
                                        .child(phrase),
                                ),
                            )
                            .section(
                                ListSection::new()
                                    .row(
                                        ListRow::new("lock", "Lock")
                                            .tinted(true)
                                            .on_click(move |_, w, cx| lock(&(), w, cx)),
                                    )
                                    .row(
                                        ListRow::new("delete", "Delete Phrase")
                                            .destructive(true)
                                            .on_click(move |_, w, cx| delete(&(), w, cx)),
                                    ),
                            ),
                    )
                    .into_any_element()
            }
        }
    }
}
