//! Create Wallet
//!
//! The recovery-phrase path for people who want to hold their own key: reveal 12 words behind a
//! mask, confirm three of them from shuffled choices, and land on the new address. Backing up can
//! wait, but the wallet then says plainly that it isn't backed up.
//! @order 19
//! @height 600

use gpui::{div, prelude::*, px, AnyElement, ClipboardItem, Context, FontWeight, Window};

use crate::icons::{icon, ARROW_LEFT, CHECK, COPY};
use crate::theme::ActiveTheme;
use crate::ui::address::{Address, AddressTruncation};
use crate::ui::alert::{Alert, AlertIcon};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::Card;
use crate::ui::checkbox::Checkbox;
use crate::ui::toast::{toast, Toast, Toaster};
use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

const MONO: &str = "Geist Mono";

/// Lucide's `eye` (ISC license). The shared icon set has no eye yet, so it lives here.
const EYE: &[u8] = concat!(
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#,
    r#"<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/>"#,
    r#"<circle cx="12" cy="12" r="3"/>"#,
    "</svg>"
)
.as_bytes();

/// A fixed sample phrase, not a valid BIP-39 phrase on purpose. The mock never generates a real
/// key, so nobody can copy this into a real wallet and lose money. A real app generates the
/// phrase on the device from a CSPRNG.
const PHRASE: [&str; 12] = [
    "orbit", "lantern", "quiet", "harbor", "maple", "cobalt", "ripple", "fossil", "tender", "vivid", "anchor",
    "glimpse",
];

/// The new wallet's address: a fake, patterned address that belongs to no one.
const NEW_ADDRESS: &str = "0x0000000000000000000000000000000000000B0b";

/// The words asked for on the confirm step, by 0-based position in `PHRASE` (#3, #7, #11), each
/// with its choices as positions in `PHRASE`. The order is a fixed hand shuffle so the demo is
/// the same every time; a real app shuffles with a CSPRNG and picks the positions at random.
const QUESTIONS: [(usize, [usize; 4]); 3] = [(2, [3, 2, 11, 1]), (6, [7, 4, 8, 6]), (10, [9, 0, 10, 5])];

#[derive(Clone, Copy, Default, PartialEq)]
enum Step {
    #[default]
    Reveal,
    Confirm,
    Ready {
        backed_up: bool,
    },
}

impl Step {
    fn number(self) -> usize {
        match self {
            Step::Reveal => 1,
            Step::Confirm => 2,
            Step::Ready { .. } => 3,
        }
    }
}

#[derive(Default)]
pub struct CreateWalletPattern {
    step: Step,
    /// The words are visible right now.
    shown: bool,
    /// The words have been shown at least once; hiding them again doesn't undo that.
    revealed: bool,
    written_down: bool,
    /// The chip picked for each question, as an index into its choices.
    picks: [Option<usize>; 3],
}

impl CreateWalletPattern {
    fn go(&mut self, step: Step, cx: &mut Context<Self>) {
        self.step = step;
        if step == Step::Confirm {
            self.picks = [None; 3];
        }
        cx.notify();
    }

    fn start_over(&mut self, cx: &mut Context<Self>) {
        *self = Self::default();
        cx.notify();
    }

    fn correct(&self, question: usize) -> Option<bool> {
        let (answer, choices) = QUESTIONS[question];
        self.picks[question].map(|pick| choices[pick] == answer)
    }
}

impl Render for CreateWalletPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let step = self.step;

        // Three segments, filled up to the current step.
        let strip = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().flex().gap_1p5().children((1..=3).map(|n| {
                div().flex_1().h(px(4.0)).rounded_full().bg(if n <= step.number() {
                    theme.primary
                } else {
                    theme.muted
                })
            })))
            .child(div().text_xs().text_color(theme.muted_foreground).child(format!(
                "Step {} of 3 \u{00b7} {}",
                step.number(),
                match step {
                    Step::Reveal => "Save your phrase",
                    Step::Confirm => "Check your copy",
                    Step::Ready { .. } => "Done",
                }
            )));

        let (title, description, body): (&str, &str, AnyElement) = match step {
            Step::Reveal => (
                "Save your recovery phrase",
                "These 12 words are the only way to restore this wallet. Write them down in order, on paper.",
                self.reveal(cx),
            ),
            Step::Confirm => (
                "Confirm your phrase",
                "Pick the right word for each number to show your copy is complete.",
                self.confirm(cx),
            ),
            Step::Ready { backed_up } => ("Wallet ready", "Your new address is ready to receive funds.", {
                let warning = (!backed_up).then(|| {
                    Alert::new("This wallet isn't backed up")
                        .icon(AlertIcon::TriangleAlert)
                        .description(
                            "If you lose this device, the funds are gone. Save the phrase before you add money.",
                        )
                        .action(
                            Button::new("back-up-now", "Back up now")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(cx.listener(|this, _, _, cx| this.go(Step::Reveal, cx))),
                        )
                });
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_3()
                            .rounded(theme.radius)
                            .border_1()
                            .border_color(theme.border)
                            .child(div().text_xs().text_color(theme.muted_foreground).child("Your address"))
                            .child(Address::new("new-wallet", NEW_ADDRESS).truncation(AddressTruncation::Medium)),
                    )
                    .children(warning)
                    .when(backed_up, |this| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(icon(CHECK).size(px(14.0)).text_color(theme.foreground))
                                .child("Backed up. Keep the paper offline, away from photos and cloud notes."),
                        )
                    })
                    .into_any_element()
            }),
        };

        let footer: AnyElement = match step {
            Step::Reveal => div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    Button::new("skip", "Back up later")
                        .variant(ButtonVariant::Link)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(|this, _, _, cx| this.go(Step::Ready { backed_up: false }, cx))),
                )
                .child(
                    Button::new("continue", "Continue")
                        .disabled(!(self.revealed && self.written_down))
                        .on_click(cx.listener(|this, _, _, cx| this.go(Step::Confirm, cx))),
                )
                .into_any_element(),
            Step::Confirm => {
                let all_right = (0..QUESTIONS.len()).all(|q| self.correct(q) == Some(true));
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        Button::new("back", "Back")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .leading(icon(ARROW_LEFT).size(px(14.0)).text_color(theme.foreground))
                            .on_click(cx.listener(|this, _, _, cx| this.go(Step::Reveal, cx))),
                    )
                    .child(
                        Button::new("confirm", "Confirm")
                            .disabled(!all_right)
                            .on_click(cx.listener(|this, _, _, cx| this.go(Step::Ready { backed_up: true }, cx))),
                    )
                    .into_any_element()
            }
            Step::Ready { .. } => div()
                .w_full()
                .flex()
                .justify_end()
                .child(
                    Button::new("start-over", "Start over")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(|this, _, _, cx| this.start_over(cx))),
                )
                .into_any_element(),
        };

        div()
            .w(px(440.0))
            .flex()
            .flex_col()
            .child(
                Card::new()
                    .title(title)
                    .description(description)
                    .child(div().flex().flex_col().gap_5().child(strip).child(body))
                    .footer(footer),
            )
            .child(Toaster::new())
    }
}

impl CreateWalletPattern {
    fn reveal(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let shown = self.shown;

        // GPUI has no blur filter, so a hidden word is a muted block. Every block is the same
        // width, so the mask doesn't give away how long each word is.
        let cell = |ix: usize| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap_2()
                .h(px(34.0))
                .px_2p5()
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .bg(theme.muted.opacity(0.4))
                .child(
                    div()
                        .w(px(18.0))
                        .text_xs()
                        .font_family(MONO)
                        .text_color(theme.muted_foreground)
                        .child(format!("{}", ix + 1)),
                )
                .child(if shown {
                    div()
                        .text_sm()
                        .font_family(MONO)
                        .text_color(theme.foreground)
                        .child(PHRASE[ix])
                        .into_any_element()
                } else {
                    div()
                        .w(px(64.0))
                        .h(px(10.0))
                        .rounded_full()
                        .bg(theme.muted_foreground.opacity(0.3))
                        .into_any_element()
                })
        };
        let grid = div()
            .flex()
            .flex_col()
            .gap_2()
            .children((0..4).map(|row| div().flex().gap_2().children((0..3).map(|col| cell(row * 3 + col)))));

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(grid)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("show", if shown { "Hide phrase" } else { "Show phrase" })
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .leading(icon(EYE).size(px(14.0)).text_color(theme.foreground))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.shown = !this.shown;
                                this.revealed |= this.shown;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("copy", "Copy")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(!shown)
                            .leading(icon(COPY).size(px(14.0)).text_color(theme.foreground))
                            .on_click(|_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(PHRASE.join(" ")));
                                toast(
                                    Toast::new("Phrase copied")
                                        .description("Paste it somewhere offline, then copy something else over it."),
                                    cx,
                                );
                            }),
                    ),
            )
            .child(
                Checkbox::new("written-down", self.written_down)
                    .label("I wrote it down somewhere safe")
                    .on_toggle(cx.listener(|this, checked: &bool, _, cx| {
                        this.written_down = *checked;
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    fn confirm(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        div()
            .flex()
            .flex_col()
            .gap_4()
            .children(QUESTIONS.iter().enumerate().map(|(q, &(answer, choices))| {
                let wrong = self.correct(q) == Some(false);
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("Word #{}", answer + 1)),
                    )
                    .child(
                        choices.iter().fold(
                            ToggleGroup::new(("question", q), ToggleGroupMode::Single)
                                .variant(ToggleVariant::Outline)
                                .size(ToggleSize::Sm)
                                .spacing(px(6.0))
                                .selected(self.picks[q])
                                .on_change(cx.listener(move |this, selected: &Vec<usize>, _, cx| {
                                    this.picks[q] = selected.first().copied();
                                    cx.notify();
                                })),
                            |group, &word| group.item(PHRASE[word]),
                        ),
                    )
                    .when(wrong, |this| {
                        this.child(
                            div()
                                .text_xs()
                                .text_color(theme.destructive)
                                .child(format!("That isn't word #{}. Check your copy.", answer + 1)),
                        )
                    })
            }))
            .into_any_element()
    }
}
