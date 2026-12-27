//! NFC
//!
//! Read a tag to list what it holds, or write a link or some text to one. A link can open this app
//! when the tag is tapped. Android has no scanning sheet, so the app shows one. In the browser a
//! sample tag stands in for a real one.
//! @order 22

use gpui::{
    AnyElement, App, AsyncApp, Context, Entity, FocusHandle, FontWeight, Hsla, SharedString, Subscription, Task,
    Window, div, prelude::*, px,
};

use crate::android::bottom_sheet::BottomSheet;
use crate::android::kit::{Colors, TypeScale, colors, modal_focus, on_back, safe_area, symbols, text, text_button};
use crate::android::nfc::{NFC, ScanSheet, TAG_WRITTEN, open_link, package_name};
use crate::android::switch::Switch;
use crate::android::top_app_bar::icon_button;
use crate::icons::icon;
use crate::ui::input::{InputEvent, TextInput};
use crate::ui::nfc::{self, Availability, Message, NfcError, Record, Tag};

/// The links the app's manifest opens from a tag, and the one the demo writes.
const APP_LINKS: &str = "https://ui.hyuskui.com/nfc/";
const LINK: &str = "https://ui.hyuskui.com/nfc/42";
const TEXT: &str = "Table 12, by the window";

#[derive(Default)]
enum Screen {
    #[default]
    Start,
    Tag(Tag),
    Write,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Link,
    Text,
}

/// The sheet over the screen once a read or write is over.
enum Outcome {
    Written(SharedString),
    Failed(SharedString),
}

struct Fields {
    link: Entity<TextInput>,
    text: Entity<TextInput>,
    _changes: [Subscription; 2],
}

pub struct NfcTags {
    screen: Screen,
    kind: Kind,
    open_app: bool,
    /// The read or write the sheet is waiting for.
    task: Option<Task<()>>,
    outcome: Option<Outcome>,
    availability: Option<Availability>,
    package: Option<String>,
    /// The screen's own focus, so Back reaches it.
    focus: Option<FocusHandle>,
    fields: Option<Fields>,
    watchers: Option<[Subscription; 2]>,
}

impl Default for NfcTags {
    fn default() -> Self {
        Self {
            screen: Screen::Start,
            kind: Kind::Link,
            open_app: true,
            task: None,
            outcome: None,
            availability: None,
            package: None,
            focus: None,
            fields: None,
            watchers: None,
        }
    }
}

impl NfcTags {
    fn setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.watchers.is_some() {
            return;
        }
        self.watchers = Some([
            // NFC may have been turned on or off in Settings meanwhile.
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    this.check(cx);
                    cx.notify();
                }
            }),
            // Leaving the screen ends reader mode.
            cx.on_release(|this, cx| {
                if this.task.is_some() {
                    nfc::cancel(cx);
                }
            }),
        ]);
        let field = |value: &'static str, cx: &mut Context<Self>| {
            cx.new(|cx| TextInput::new(cx).default_value(value).bare().font_size(px(16.0)))
        };
        let link = field(LINK, cx);
        let text = field(TEXT, cx);
        let changes = [&link, &text].map(|input| cx.subscribe(input, |_, _, _: &InputEvent, cx| cx.notify()));
        self.fields = Some(Fields {
            link,
            text,
            _changes: changes,
        });
        // Off Android, where the tag is pretend, the app record names the gallery.
        self.package =
            package_name().or_else(|| (!cfg!(target_os = "android")).then(|| "com.hyuskui.gallery".to_string()));
        self.check(cx);
    }

    fn check(&mut self, cx: &mut Context<Self>) {
        let availability = nfc::availability(cx);
        self.availability = Some(availability);
        if availability != Availability::Ready && self.task.is_some() {
            nfc::cancel(cx);
            self.task = None;
        }
    }

    /// The message the Write screen describes.
    fn message(&self, cx: &App) -> Message {
        let Some(fields) = &self.fields else {
            return Message::default();
        };
        match self.kind {
            Kind::Link => {
                let url = fields.link.read(cx).text().trim().to_string();
                if url.is_empty() {
                    Message::default()
                } else if self.open_app {
                    Message::app_link(url, self.package.as_deref())
                } else {
                    Message::link(url)
                }
            }
            Kind::Text => {
                let text = fields.text.read(cx).text().to_string();
                if text.trim().is_empty() {
                    Message::default()
                } else {
                    Message::text(text)
                }
            }
        }
    }

    /// Reads the next tag, or writes `message` to it.
    fn scan(&mut self, message: Option<Message>, cx: &mut Context<Self>) {
        self.outcome = None;
        let writing = message.is_some();
        let done = message.as_ref().map(written_line);
        let answer = match message {
            Some(message) => nfc::write(message, cx),
            None => nfc::read(cx),
        };
        self.task = Some(cx.spawn(async move |this, cx: &mut AsyncApp| {
            let answer = answer.await;
            let _ = this.update(cx, |this, cx| {
                this.task = None;
                match answer {
                    Ok(_) if writing => this.outcome = done.map(Outcome::Written),
                    Ok(tag) => this.screen = Screen::Tag(tag),
                    Err(NfcError::Cancelled) => {}
                    Err(NfcError::Off | NfcError::Unsupported) => this.check(cx),
                    Err(error) => this.outcome = Some(Outcome::Failed(error.to_string().into())),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        nfc::cancel(cx);
        self.task = None;
        cx.notify();
    }

    /// Takes focus back from a text field (closing its keyboard) or a sheet that's closing.
    fn refocus(&self, window: &mut Window, cx: &mut App) {
        if let Some(focus) = &self.focus {
            window.focus(focus, cx);
        }
    }

    fn show(&mut self, screen: Screen, cx: &mut Context<Self>) {
        self.screen = screen;
        cx.notify();
    }
}

/// What the Tag written sheet says tapping the tag now does.
fn written_line(message: &Message) -> SharedString {
    let Some(url) = message.link_value() else {
        return "Your text is on the tag.".into();
    };
    if message.app().is_none() {
        return "Tapping it now opens the link.".into();
    }
    match url.strip_prefix(APP_LINKS) {
        Some(id) => format!("Tapping it now opens this app on /nfc/{id}.").into(),
        None => "Tapping it now opens this app.".into(),
    }
}

/// The tag's records as (value, what it is).
fn rows(tag: &Tag) -> Vec<(SharedString, &'static str)> {
    let rows: Vec<(SharedString, &'static str)> = tag
        .message
        .records
        .iter()
        .map(|record| match record {
            Record::Link(url) => (url.clone().into(), "Link"),
            Record::Text { text, .. } => (text.clone().into(), "Text"),
            Record::App(package) => (package.clone().into(), "Opens on tap"),
            Record::Mime { kind, data } => (format!("{kind}, {} bytes", data.len()).into(), "Data"),
            Record::Other { payload, .. } => (format!("{} bytes", payload.len()).into(), "Other record"),
        })
        .collect();
    if rows.is_empty() {
        vec![("Nothing on this tag".into(), "Blank")]
    } else {
        rows
    }
}

/// The chip, the space and whether it's locked, as far as the platform said.
fn info_line(tag: &Tag) -> String {
    let mut parts = Vec::new();
    if let Some(kind) = &tag.info.kind {
        parts.push(kind.to_string());
    }
    if let Some(capacity) = tag.info.capacity {
        let used = if tag.message.is_empty() {
            0
        } else {
            tag.message.size().unwrap_or(0)
        };
        parts.push(format!("{capacity} bytes, {} free", capacity.saturating_sub(used)));
    }
    parts.push(if tag.info.writable { "Writable" } else { "Locked" }.to_string());
    parts.join(" · ")
}

/// A medium filled button: a 56dp pill in the primary color.
fn filled_button(
    id: &'static str,
    label: &'static str,
    c: &Colors,
    handler: impl Fn(&mut Window, &mut App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .h(px(56.0))
        .px(px(24.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(c.primary)
        .text_color(c.on_primary)
        .type_scale(text::TITLE_MEDIUM)
        .font_weight(FontWeight::MEDIUM)
        .active(|s| s.opacity(0.9))
        .child(label)
        .on_click(move |_, window, cx| handler(window, cx))
}

/// An icon, a headline and a line under it, centered.
fn message_block(symbol: &'static [u8], title: &'static str, body: SharedString, c: &Colors) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .px(px(32.0))
        .child(icon(symbol).size(px(48.0)).text_color(c.on_surface))
        .child(
            div()
                .mt(px(20.0))
                .type_scale(text::HEADLINE_SMALL)
                .text_center()
                .child(title),
        )
        .child(
            div()
                .mt(px(16.0))
                .type_scale(text::BODY_MEDIUM)
                .text_center()
                .text_color(c.on_surface_variant)
                .child(body),
        )
}

/// A listener's `()` event as the plain handler the buttons take.
fn click(
    cx: &mut Context<NfcTags>,
    action: impl Fn(&mut NfcTags, &mut Window, &mut Context<NfcTags>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let listener = cx.listener(move |this, _: &(), window, cx| action(this, window, cx));
    move |window, cx| listener(&(), window, cx)
}

impl NfcTags {
    fn start_page(&self, c: &Colors, cx: &mut Context<Self>) -> gpui::Div {
        let page = div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .pb(px(64.0));
        match self.availability {
            Some(Availability::Off) => {
                page.child(message_block(
                    NFC,
                    "NFC is off",
                    "To read and write tags, turn on NFC in Settings.".into(),
                    c,
                ))
                .child(div().mt(px(16.0)).child(filled_button(
                    "nfc-settings",
                    "Open settings",
                    c,
                    |_, cx| nfc::open_settings(cx),
                )))
            }
            Some(Availability::Unsupported) => page.child(message_block(
                NFC,
                "No NFC",
                "This device can't read NFC tags.".into(),
                c,
            )),
            _ => page
                .child(message_block(
                    NFC,
                    "Read and write tags",
                    "Hold the back of your phone near a tag. A tag can hold a link, some text, or a link that \
                     opens this app."
                        .into(),
                    c,
                ))
                .child(div().mt(px(64.0)).child(filled_button(
                    "nfc-read",
                    "Read tag",
                    c,
                    click(cx, |this, _, cx| this.scan(None, cx)),
                )))
                .child(div().mt(px(8.0)).child(text_button(
                    "nfc-write",
                    "Write tag",
                    c.primary,
                    click(cx, |this, _, cx| this.show(Screen::Write, cx)),
                ))),
        }
    }

    fn tag_page(&self, tag: &Tag, c: &Colors, cx: &mut Context<Self>) -> gpui::Div {
        let records = rows(tag).into_iter().map(|(value, kind)| {
            div()
                .px(px(16.0))
                .py(px(8.0))
                .flex()
                .flex_col()
                .child(div().type_scale(text::BODY_LARGE).line_clamp(4).child(value))
                .child(
                    div()
                        .type_scale(text::BODY_SMALL)
                        .text_color(c.on_surface_variant)
                        .child(kind),
                )
        });
        let link = tag
            .message
            .link_value()
            .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
            .map(str::to_string);
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("nfc-records")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .pt(px(8.0))
                    .children(records)
                    .child(
                        div()
                            .px(px(16.0))
                            .py(px(8.0))
                            .type_scale(text::BODY_SMALL)
                            .text_color(c.on_surface_variant)
                            .child(info_line(tag)),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.0))
                    .pb(px(16.0))
                    .when_some(link, |this, url| {
                        this.child(filled_button("nfc-open", "Open link", c, move |_, _| open_link(&url)))
                    })
                    .child(text_button(
                        "nfc-again",
                        "Scan again",
                        c.primary,
                        click(cx, |this, _, cx| this.scan(None, cx)),
                    )),
            )
    }

    fn segment(&self, kind: Kind, label: &'static str, c: &Colors, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.kind == kind;
        let press = click(cx, move |this, window, cx| {
            this.kind = kind;
            // The other field is leaving the screen; its keyboard goes with it.
            this.refocus(window, cx);
            cx.notify();
        });
        div()
            .id(label)
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .cursor_pointer()
            .type_scale(text::LABEL_LARGE)
            .font_weight(FontWeight::MEDIUM)
            // GPUI clips to a rectangle, so the fill rounds its own outer corners.
            .map(|this| match kind {
                Kind::Link => this.rounded_l(px(20.0)),
                Kind::Text => this.rounded_r(px(20.0)),
            })
            .when(selected, |this| {
                this.bg(c.surface_container)
                    .child(icon(symbols::CHECK).size(px(18.0)).text_color(c.on_surface))
            })
            .active(|s| s.bg(c.on_surface.opacity(0.10)))
            .child(label)
            .on_click(move |_, window, cx| press(window, cx))
    }

    /// Material's outlined text field around hyuskui's input, which brings the keyboard.
    fn field(
        &self,
        label: &'static str,
        input: &Entity<TextInput>,
        c: &Colors,
        window: &Window,
        cx: &App,
    ) -> gpui::Div {
        let focused = input.read(cx).is_focused(window);
        let (border, width, label_color): (Hsla, f32, Hsla) = if focused {
            (c.primary, 2.0, c.primary)
        } else {
            (c.outline, 1.0, c.on_surface_variant)
        };
        let focus = input.clone();
        div()
            .relative()
            .child(
                div()
                    .id(label)
                    .h(px(56.0))
                    .rounded(px(4.0))
                    .border_color(border)
                    .map(|this| if width > 1.0 { this.border_2() } else { this.border_1() })
                    .px(px(16.0 - width))
                    .flex()
                    .items_center()
                    .child(input.clone())
                    .on_click(move |_, window, cx| {
                        let handle = gpui::Focusable::focus_handle(focus.read(cx), cx);
                        window.focus(&handle, cx);
                    }),
            )
            .child(
                div()
                    .absolute()
                    .top(px(-8.0))
                    .left(px(12.0))
                    .px(px(4.0))
                    .bg(c.surface)
                    .type_scale(text::BODY_SMALL)
                    .text_color(label_color)
                    .child(label),
            )
    }

    fn write_page(&mut self, c: &Colors, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let message = self.message(cx);
        let size = message.size().ok().filter(|_| !message.is_empty());
        let segments = div()
            .h(px(40.0))
            .rounded_full()
            .border_1()
            .border_color(c.outline)
            .flex()
            .child(self.segment(Kind::Link, "Link", c, cx))
            .child(div().w(px(1.0)).h_full().bg(c.outline))
            .child(self.segment(Kind::Text, "Text", c, cx));
        let field = self.fields.as_ref().map(|fields| match self.kind {
            Kind::Link => self.field("Link", &fields.link, c, window, cx),
            Kind::Text => self.field("Text", &fields.text, c, window, cx),
        });
        let toggle = cx.listener(|this, on: &bool, _, cx| {
            this.open_app = *on;
            cx.notify();
        });
        let explanation = if self.open_app {
            "Tapping the tag opens this app on the linked screen, even when it is closed. A phone without \
             the app opens the app's Play Store page."
        } else {
            "Tapping the tag opens the link in the browser, or in an app Android has verified for it."
        };
        let supporting = |line: SharedString| {
            div()
                .type_scale(text::BODY_MEDIUM)
                .text_color(c.on_surface_variant)
                .child(line)
        };
        let button = filled_button(
            "nfc-write-tag",
            "Write to tag",
            c,
            click(cx, |this, window, cx| {
                this.refocus(window, cx);
                let message = this.message(cx);
                if !message.is_empty() {
                    this.scan(Some(message), cx);
                }
            }),
        );
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("nfc-form")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(16.0))
                    .pt(px(4.0))
                    .flex()
                    .flex_col()
                    .gap(px(24.0))
                    .child(segments)
                    .children(field)
                    .when(self.kind == Kind::Link, |this| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(16.0))
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .child(div().type_scale(text::BODY_LARGE).child("Open this app on tap"))
                                        .child(supporting("Adds an app record to the tag".into())),
                                )
                                .child(
                                    Switch::new("nfc-open-app", self.open_app)
                                        .on_toggle(move |on, window, cx| toggle(on, window, cx)),
                                ),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .when(self.kind == Kind::Link, |this| {
                                this.child(supporting(explanation.into()))
                            })
                            .children(size.map(|size| supporting(format!("Uses {size} bytes").into()))),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .justify_center()
                    .py(px(16.0))
                    .child(button.when(message.is_empty(), |this| this.opacity(0.38))),
            )
    }

    /// Tag written, or why the read or write didn't finish.
    fn outcome_sheet(&self, c: &Colors, cx: &mut Context<Self>) -> AnyElement {
        let close = |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            // The sheet would hand focus to the scanning sheet it followed, which is gone.
            this.refocus(window, cx);
            if matches!(this.outcome.take(), Some(Outcome::Written(_))) {
                this.screen = Screen::Start;
            }
            cx.notify();
        };
        let (symbol, title, body) = match &self.outcome {
            Some(Outcome::Written(line)) => (TAG_WRITTEN, "Tag written", line.clone()),
            Some(Outcome::Failed(reason)) => (NFC, "That didn't work", reason.clone()),
            None => (NFC, "", SharedString::default()),
        };
        let dismiss = click(cx, move |this, window, cx| close(this, window, cx));
        BottomSheet::new("nfc-outcome", self.outcome.is_some())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt(px(20.0))
                    .pb(px(12.0))
                    .text_color(c.on_surface)
                    .child(message_block(symbol, title, body, c))
                    .child(div().mt(px(24.0)).child(filled_button(
                        "nfc-done",
                        "Done",
                        c,
                        click(cx, move |this, window, cx| close(this, window, cx)),
                    ))),
            )
            .on_dismiss(dismiss)
            .into_any_element()
    }
}

impl Render for NfcTags {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.setup(window, cx);
        let c = colors(cx);
        let insets = safe_area(window, cx);
        let (title, page) = match std::mem::take(&mut self.screen) {
            Screen::Start => ("NFC tags", self.start_page(&c, cx)),
            Screen::Tag(tag) => {
                let page = self.tag_page(&tag, &c, cx);
                self.screen = Screen::Tag(tag);
                ("Tag", page)
            }
            Screen::Write => {
                self.screen = Screen::Write;
                ("Write tag", self.write_page(&c, window, cx))
            }
        };
        // Close and Back return to the start. There, Back is the app's own.
        let inner = !matches!(self.screen, Screen::Start);
        let back = click(cx, |this, window, cx| {
            this.refocus(window, cx);
            this.show(Screen::Start, cx);
        });
        let close = click(cx, |this, window, cx| {
            this.refocus(window, cx);
            this.show(Screen::Start, cx);
        });
        let focus = modal_focus("nfc-focus", true, window, cx);
        self.focus = Some(focus.clone());
        let bar = div()
            .flex_none()
            .h(px(64.0))
            .px(px(4.0))
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(icon_button("nfc-close", symbols::CLOSE, c.on_surface, close))
            .child(
                div()
                    .type_scale(text::TITLE_LARGE)
                    .font_weight(FontWeight::MEDIUM)
                    .child(title),
            );
        let cancel = click(cx, |this, _, cx| this.cancel(cx));
        let outcome = self.outcome_sheet(&c, cx);
        let screen = div()
            .id("nfc")
            .track_focus(&focus)
            .size_full()
            .flex()
            .flex_col()
            .pt(insets.top)
            .pb(insets.bottom)
            .bg(c.surface)
            .text_color(c.on_surface)
            .font_family(text::FONT)
            .child(bar)
            .child(page)
            .child(ScanSheet::new("nfc-scan", self.task.is_some()).on_cancel(cancel))
            .child(outcome);
        if inner {
            on_back(screen, Some(std::rc::Rc::new(back)))
        } else {
            screen
        }
    }
}
