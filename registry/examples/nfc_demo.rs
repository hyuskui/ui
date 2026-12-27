use gpui::{AnyElement, Context, FontWeight, SharedString, Subscription, Window, div, prelude::*, px};

use crate::icons::{CIRCLE_CHECK_BIG, NFC, SMARTPHONE_NFC, icon};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::input::TextInput;
use crate::ui::nfc::{Message, NfcError, Record, Tag, TagInfo};
use crate::ui::switch::Switch;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupMode};

/// The demo's link. In the gallery apps this path opens the app (see the setup docs), and anywhere
/// else it lands on these docs.
const LINK: &str = "https://ui.hyuskui.com/nfc/42";
const TEXT: &str = "Table 12, by the window";
const ANDROID_PACKAGE: &str = "com.hyuskui.gallery";
/// An NTAG215 sticker: 504 bytes of NDEF.
const CAPACITY: usize = 504;

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Read,
    Write,
}

enum Outcome {
    Read(Tag),
    Wrote(Tag),
    Failed(NfcError),
}

/// A browser has no NFC, so this preview keeps a pretend tag as raw NDEF bytes and runs the same
/// encoder and decoder the iOS and Android backends use. Tapping the tag stands in for holding a
/// phone near it.
pub struct NfcDemo {
    /// What the pretend tag holds, byte for byte. Starts blank.
    bytes: Vec<u8>,
    text_mode: bool,
    app_record: bool,
    scanning: Option<Op>,
    outcome: Option<Outcome>,
    /// Redraws as the fields change, so the size line follows the typing.
    watching: Vec<Subscription>,
}

impl Default for NfcDemo {
    fn default() -> Self {
        Self {
            bytes: Vec::new(),
            text_mode: false,
            app_record: true,
            scanning: None,
            outcome: None,
            watching: Vec::new(),
        }
    }
}

impl NfcDemo {
    fn info(&self) -> TagInfo {
        TagInfo {
            kind: Some("NTAG215".into()),
            capacity: Some(CAPACITY),
            writable: true,
        }
    }

    /// The tag came near: finish whatever is waiting for it.
    fn tap(&mut self, message: Message) {
        let Some(op) = self.scanning.take() else { return };
        self.outcome = Some(match op {
            Op::Read => {
                let read = if self.bytes.is_empty() {
                    Ok(Message::default())
                } else {
                    Message::from_ndef(&self.bytes)
                };
                match read {
                    Ok(message) => Outcome::Read(Tag {
                        message,
                        info: self.info(),
                    }),
                    Err(error) => Outcome::Failed(error),
                }
            }
            Op::Write => match message.to_ndef() {
                Ok(bytes) if bytes.len() > CAPACITY => Outcome::Failed(NfcError::TooLarge {
                    needed: bytes.len(),
                    capacity: CAPACITY,
                }),
                Ok(bytes) => {
                    self.bytes = bytes;
                    Outcome::Wrote(Tag {
                        message,
                        info: self.info(),
                    })
                }
                Err(error) => Outcome::Failed(error),
            },
        });
    }

    fn records(message: &Message, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let (border, muted) = (theme.border, theme.muted_foreground);
        if message.is_empty() {
            return div()
                .text_sm()
                .text_color(muted)
                .child("The tag is blank.")
                .into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .rounded(theme.radius)
            .border_1()
            .border_color(border)
            .children(message.records.iter().enumerate().map(|(i, record)| {
                let (value, label): (String, &str) = match record {
                    Record::Link(url) => (url.clone(), "Link"),
                    Record::Text { text, .. } => (text.clone(), "Text"),
                    Record::App(package) => (package.clone(), "Opens on tap, on Android"),
                    Record::Mime { kind, data } => (format!("{} bytes", data.len()), kind.as_str()),
                    Record::Other { payload, .. } => (format!("{} bytes", payload.len()), "Other record"),
                };
                div()
                    .px(px(12.0))
                    .py(px(8.0))
                    .when(i > 0, |row| row.border_t_1().border_color(border))
                    .child(div().text_sm().truncate().child(value))
                    .child(div().text_xs().text_color(muted).child(SharedString::from(label)))
            }))
            .into_any_element()
    }

    fn outcome(&self, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        match &self.outcome {
            None => div()
                .text_sm()
                .text_color(muted)
                .child("Read the tag, or write a link or some text to it. Then tap the tag to bring it near.")
                .into_any_element(),
            Some(Outcome::Read(tag)) => div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(Self::records(&tag.message, cx))
                .child(div().text_xs().text_color(muted).child(format!(
                    "NTAG215 · {} bytes, {} free · Writable",
                    CAPACITY,
                    CAPACITY - self.bytes.len()
                )))
                .into_any_element(),
            Some(Outcome::Wrote(tag)) => {
                let opens = if tag.message.app().is_some() {
                    "Tapping it now opens this app on the link, or its store page where the app isn't installed."
                } else if tag.message.link_value().is_some() {
                    "Tapping it now opens the link."
                } else {
                    "Tapping it now shows the text."
                };
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.0))
                    .child(icon(CIRCLE_CHECK_BIG).size(px(18.0)).text_color(theme.primary))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Tag written"))
                            .child(div().text_xs().text_color(muted).child(opens)),
                    )
                    .into_any_element()
            }
            Some(Outcome::Failed(error)) => div()
                .text_sm()
                .text_color(theme.destructive)
                .child(error.to_string())
                .into_any_element(),
        }
    }
}

impl Render for NfcDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let link = window.use_keyed_state("nfc-demo-link", cx, |_, cx| TextInput::new(cx).default_value(LINK));
        let text = window.use_keyed_state("nfc-demo-text", cx, |_, cx| TextInput::new(cx).default_value(TEXT));
        if self.watching.is_empty() {
            self.watching = vec![
                cx.observe(&link, |_, _, cx| cx.notify()),
                cx.observe(&text, |_, _, cx| cx.notify()),
            ];
        }
        let field = if self.text_mode { text.clone() } else { link.clone() };
        let value = field.read(cx).text().to_string();
        let message = match (self.text_mode, self.app_record) {
            (true, _) => Message::text(value),
            (false, true) => Message::app_link(value, Some(ANDROID_PACKAGE)),
            (false, false) => Message::link(value),
        };
        let size = match message.size() {
            Ok(n) => format!("Uses {n} of the tag's {CAPACITY} bytes"),
            Err(error) => error.to_string(),
        };

        let theme = cx.theme().clone();
        let scanning = self.scanning;

        // The phone: what an app shows.
        let phone = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                ToggleGroup::new("nfc-demo-kind", ToggleGroupMode::Single)
                    .item("Link")
                    .item("Text")
                    .selected([usize::from(self.text_mode)])
                    .on_change(cx.listener(|this, picked: &Vec<usize>, _, cx| {
                        if let Some(&i) = picked.first() {
                            this.text_mode = i == 1;
                            cx.notify();
                        }
                    })),
            )
            .child(field)
            .when(!self.text_mode, |col| {
                col.child(
                    Switch::new("nfc-demo-app", self.app_record)
                        .label("Open this app on tap")
                        .description("Adds an app record to the tag")
                        .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                            this.app_record = *on;
                            cx.notify();
                        })),
                )
            })
            .child(div().text_xs().text_color(theme.muted_foreground).child(size))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        Button::new("nfc-demo-write", "Write to tag")
                            .disabled(scanning.is_some())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.scanning = Some(Op::Write);
                                this.outcome = None;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("nfc-demo-read", "Read tag")
                            .variant(ButtonVariant::Secondary)
                            .disabled(scanning.is_some())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.scanning = Some(Op::Read);
                                this.outcome = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div().pt(px(4.0)).child(match scanning {
                    Some(_) => div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(icon(SMARTPHONE_NFC).size(px(18.0)).text_color(theme.primary))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Ready to scan"))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.muted_foreground)
                                                .child("Tap the tag to bring it near."),
                                        ),
                                ),
                        )
                        .child(
                            Button::new("nfc-demo-cancel", "Cancel")
                                .variant(ButtonVariant::Ghost)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.scanning = None;
                                    this.outcome = Some(Outcome::Failed(NfcError::Cancelled));
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                    None => self.outcome(cx),
                }),
            );

        // The tag itself, which the reader taps.
        let tag_message = message.clone();
        let (primary, border, accent) = (theme.primary, theme.border, theme.accent);
        let held = if self.bytes.is_empty() {
            "Blank".to_string()
        } else {
            format!("{} bytes", self.bytes.len())
        };
        let tag = div()
            .id("nfc-demo-tag")
            .w(px(168.0))
            .h(px(168.0))
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .rounded_full()
            .border_2()
            .border_color(if scanning.is_some() { primary } else { border })
            .bg(theme.card)
            .when(scanning.is_some(), |tag| {
                tag.cursor_pointer().hover(move |s| s.bg(accent))
            })
            .child(icon(NFC).size(px(32.0)).text_color(if scanning.is_some() {
                primary
            } else {
                theme.muted_foreground
            }))
            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("NTAG215"))
            .child(div().text_xs().text_color(theme.muted_foreground).child(held))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.tap(tag_message.clone());
                cx.notify();
            }));

        div()
            .w(px(600.0))
            .flex()
            .items_center()
            .gap(px(32.0))
            .text_color(theme.foreground)
            .child(phone)
            .child(tag)
    }
}
