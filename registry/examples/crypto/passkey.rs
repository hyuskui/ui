//! Passkey
//!
//! Accounts created with a single passkey prompt. The passkey's PRF output derives the keys, so
//! the same passkey restores the same EVM and Solana accounts on another device, and a signing
//! session keeps the key ready so later signatures don't prompt again until it ends.
//! @order 18
//! @height 540

use std::time::Duration;

use gpui::{
    div, prelude::*, pulsating_between, px, Animation, AnimationExt, AnyElement, Context, FontWeight, SharedString,
    Task, Window,
};

use crate::icons::{icon, LOCK};
use crate::theme::ActiveTheme;
use crate::ui::address::Address;
use crate::ui::alert::{Alert, AlertIcon, AlertVariant};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::chain_icon::ChainIcon;
use crate::ui::chains::Chain;
use crate::ui::checkbox::Checkbox;
use crate::ui::item::{Item, ItemVariant};
use crate::ui::toast::{toast, Toast, Toaster};
use crate::ui::tooltip::Tooltip;

/// Lucide's `key-round` (ISC license). The shared icon set has no key yet, so it lives here.
const KEY_ROUND: &[u8] = concat!(
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#,
    r#"<path d="M2.586 17.414A2 2 0 0 0 2 18.828V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.172a2 2 0 0 0 1.414-.586l.814-.814a6.5 6.5 0 1 0-4-4z"/>"#,
    r#"<circle cx="16.5" cy="7.5" r=".5" fill="black"/>"#,
    "</svg>"
)
.as_bytes();

/// How long the demo pretends the OS passkey sheet stays up. A real app awaits
/// `navigator.credentials.create()` or `.get()` with the PRF extension.
const PROMPT: Duration = Duration::from_millis(2400);
/// How long a signing session keeps the derived key in memory.
const SESSION_SECS: u32 = 15 * 60;
const TICK: Duration = Duration::from_secs(1);

/// Sample accounts: fake, patterned addresses that belong to no one. The mock never derives a
/// real key; a real app derives both from the passkey's PRF output.
const EVM_ACCOUNT: &str = "0x00000000000000000000000000000000000A11cE";
/// 32 bytes of base58, like a Solana public key, but mostly leading zeros: not anyone's account.
const SOLANA_ACCOUNT: &str = "1111111111111111111111111111A11cE";

#[derive(Clone, Copy, PartialEq)]
enum Intent {
    Create,
    SignIn,
    /// A new signing session for accounts that are already signed in.
    Unlock,
}

#[derive(Clone, Copy, PartialEq)]
enum Failure {
    Cancelled,
    /// The OS found no passkey for this site, or the device could not verify the user.
    NotVerified,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Stage {
    #[default]
    Choose,
    Waiting(Intent),
    /// Accounts are known. `seconds_left` is `None` once the session has ended.
    SignedIn {
        seconds_left: Option<u32>,
    },
    Failed(Intent, Failure),
}

#[derive(Default)]
pub struct PasskeyPattern {
    stage: Stage,
    /// Demo control: the next prompt fails as if the device couldn't verify the passkey.
    fail_next: bool,
    prompt: Option<Task<()>>,
    countdown: Option<Task<()>>,
}

impl PasskeyPattern {
    /// Opens the OS passkey prompt. Replacing `prompt` drops, and so cancels, an earlier one.
    fn ask(&mut self, intent: Intent, cx: &mut Context<Self>) {
        self.stage = Stage::Waiting(intent);
        let fails = self.fail_next;
        self.prompt = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PROMPT).await;
            this.update(cx, |this, cx| {
                if fails {
                    this.stage = Stage::Failed(intent, Failure::NotVerified);
                    cx.notify();
                } else {
                    this.start_session(cx);
                }
            })
            .ok();
        }));
        cx.notify();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Stage::Waiting(intent) = self.stage {
            self.prompt = None;
            self.stage = Stage::Failed(intent, Failure::Cancelled);
            cx.notify();
        }
    }

    /// Ticks the session down once a second and ends it at zero.
    fn start_session(&mut self, cx: &mut Context<Self>) {
        self.stage = Stage::SignedIn {
            seconds_left: Some(SESSION_SECS),
        };
        self.countdown = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(TICK).await;
            let running = this.update(cx, |this, cx| {
                let Stage::SignedIn {
                    seconds_left: Some(left),
                } = this.stage
                else {
                    return false;
                };
                let left = left.saturating_sub(1);
                this.stage = Stage::SignedIn {
                    seconds_left: (left > 0).then_some(left),
                };
                cx.notify();
                left > 0
            });
            if !matches!(running, Ok(true)) {
                break;
            }
        }));
        cx.notify();
    }

    /// Forgets the derived key. The accounts stay; the next signature asks for the passkey.
    fn end_session(&mut self, cx: &mut Context<Self>) {
        self.countdown = None;
        self.stage = Stage::SignedIn { seconds_left: None };
        cx.notify();
    }

    fn sign_out(&mut self, cx: &mut Context<Self>) {
        self.prompt = None;
        self.countdown = None;
        self.stage = Stage::Choose;
        cx.notify();
    }
}

impl Render for PasskeyPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let body: AnyElement =
            match self.stage {
                Stage::Choose => div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        Button::new("create", "Create account")
                            .leading(icon(KEY_ROUND).size(px(16.0)).text_color(theme.primary_foreground))
                            .on_click(cx.listener(|this, _, _, cx| this.ask(Intent::Create, cx))),
                    )
                    .child(
                        Button::new("sign-in", "Sign in with passkey")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| this.ask(Intent::SignIn, cx))),
                    )
                    .child(div().pt_1().text_xs().text_color(theme.muted_foreground).child(
                        "The passkey derives your keys, so it brings back the same accounts on any device that has it.",
                    ))
                    .into_any_element(),

                Stage::Waiting(intent) => div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .py_2()
                    .child(
                        div()
                            .size(px(56.0))
                            .rounded_full()
                            .bg(theme.muted)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon(KEY_ROUND).size(px(24.0)).text_color(theme.foreground))
                            .with_animation(
                                "passkey-pulse",
                                Animation::new(Duration::from_millis(1600))
                                    .repeat()
                                    .with_easing(pulsating_between(0.4, 1.0)),
                                |el, delta| el.opacity(delta),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Confirm with your passkey"),
                            )
                            .child(div().text_xs().text_color(theme.muted_foreground).text_center().child(
                                match intent {
                                    Intent::Create => "Your device is asking to save a new passkey for this site.",
                                    Intent::SignIn => "Choose the passkey you saved for this site.",
                                    Intent::Unlock => "Unlock signing for the next 15 minutes.",
                                },
                            )),
                    )
                    .child(
                        Button::new("cancel", "Cancel")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx))),
                    )
                    .into_any_element(),

                Stage::SignedIn { seconds_left } => {
                    let evm_chains = div().flex().children(
                        [Chain::Ethereum, Chain::Base, Chain::Arbitrum]
                            .into_iter()
                            .enumerate()
                            .map(|(ix, chain)| {
                                div()
                                    .when(ix > 0, |this| this.ml(px(-10.0)))
                                    .rounded(px(6.0))
                                    .border_2()
                                    .border_color(theme.card)
                                    .child(ChainIcon::new(chain).size(px(20.0)))
                            }),
                    );
                    let solana = div()
                        .rounded(px(6.0))
                        .border_2()
                        .border_color(theme.card)
                        .child(ChainIcon::new(Chain::Solana).size(px(20.0)));

                    let session: AnyElement = match seconds_left {
                        Some(left) => div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(Badge::new("Session active").variant(BadgeVariant::Secondary))
                            .child(
                                div()
                                    .flex_1()
                                    .text_xs()
                                    .font_family("Geist Mono")
                                    .text_color(theme.muted_foreground)
                                    .child(format!("{}:{:02} left", left / 60, left % 60)),
                            )
                            .child(
                                Button::new("end", "End session")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| this.end_session(cx))),
                            )
                            .into_any_element(),
                        None => div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(Badge::new("Session ended").variant(BadgeVariant::Outline))
                            .child(div().flex_1())
                            .child(
                                Button::new("unlock", "Start session")
                                    .size(ButtonSize::Sm)
                                    .leading(icon(LOCK).size(px(14.0)).text_color(theme.primary_foreground))
                                    .on_click(cx.listener(|this, _, _, cx| this.ask(Intent::Unlock, cx))),
                            )
                            .into_any_element(),
                    };

                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            Item::new("EVM account")
                                .description("Ethereum \u{00b7} Base \u{00b7} Arbitrum")
                                .variant(ItemVariant::Outline)
                                .media(evm_chains)
                                .actions(Address::new("evm-account", EVM_ACCOUNT).identicon(false)),
                        )
                        .child(
                            Item::new("Solana account")
                                .description("Solana")
                                .variant(ItemVariant::Outline)
                                .media(solana)
                                .actions(Address::new("solana-account", SOLANA_ACCOUNT).identicon(false)),
                        )
                        .child(div().pt_2().child(session))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(if seconds_left.is_some() {
                                    "Signatures don't ask for your passkey again until the session ends."
                                } else {
                                    "The key is forgotten. The next signature asks for your passkey."
                                }),
                        )
                        .into_any_element()
                }

                Stage::Failed(intent, failure) => {
                    let (title, description): (SharedString, SharedString) = match failure {
                        Failure::Cancelled => (
                            "Passkey prompt cancelled".into(),
                            "Nothing was created or signed. Try again when ready.".into(),
                        ),
                        Failure::NotVerified => (
                            "Couldn't verify your passkey".into(),
                            "Your device found no passkey for this site, or the check didn't pass.".into(),
                        ),
                    };
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            Alert::new(title)
                                .variant(AlertVariant::Destructive)
                                .icon(AlertIcon::CircleAlert)
                                .description(description),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    Button::new("retry", "Try again")
                                        .size(ButtonSize::Sm)
                                        .on_click(cx.listener(move |this, _, _, cx| this.ask(intent, cx))),
                                )
                                .child(
                                    Button::new("back", "Back")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if matches!(this.stage, Stage::Failed(Intent::Unlock, _)) {
                                                this.end_session(cx);
                                            } else {
                                                this.sign_out(cx);
                                            }
                                        })),
                                ),
                        )
                        .into_any_element()
                }
            };

        // Unlocking a new session happens with the accounts already known, so the card keeps
        // showing them as signed in while it waits or after the unlock fails.
        let signed_in = matches!(
            self.stage,
            Stage::SignedIn { .. } | Stage::Waiting(Intent::Unlock) | Stage::Failed(Intent::Unlock, _)
        );
        let footer: AnyElement = if signed_in {
            Button::new("sign-out", "Sign out")
                .variant(ButtonVariant::Link)
                .size(ButtonSize::Sm)
                .on_click(cx.listener(|this, _, _, cx| this.sign_out(cx)))
                .into_any_element()
        } else {
            Tooltip::new("import-note", "Encrypts an existing key once. Your passkey unlocks it.")
                .trigger(
                    Button::new("import", "Import a recovery phrase")
                        .variant(ButtonVariant::Link)
                        .size(ButtonSize::Sm)
                        .on_click(|_, _, cx| {
                            toast(
                                Toast::new("Import a recovery phrase")
                                    .description("The host opens its import flow here. The demo has none."),
                                cx,
                            )
                        }),
                )
                .into_any_element()
        };

        div()
            .w(px(460.0))
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Card::new()
                    .title(if signed_in {
                        "Your accounts"
                    } else {
                        "Accounts from a passkey"
                    })
                    .description(if signed_in {
                        "Both come from the same passkey. Sign in on another device to get them back."
                    } else {
                        "No recovery phrase to write down. Your device keeps the key."
                    })
                    .child(body)
                    .footer(div().w_full().flex().justify_center().child(footer)),
            )
            .child(
                div().flex().justify_center().child(
                    Checkbox::new("fail-next", self.fail_next)
                        .label("Demo: the next prompt fails")
                        .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                            this.fail_next = *checked;
                            cx.notify();
                        })),
                ),
            )
            .child(Toaster::new())
    }
}
