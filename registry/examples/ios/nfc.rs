//! NFC
//!
//! Read a tag to list what it holds, or write a link or some text to one. A link can open this app
//! when the tag is tapped. iOS draws the scanning sheet; the Simulator and the browser have no NFC.
//! @order 22

use gpui::{Context, Div, Entity, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::icons::{NFC, icon};
use crate::ios::button::{Button, ButtonSize, ButtonStyle};
use crate::ios::kit::{grouped_background, is_dark, safe_area, system, text};
use crate::ios::list::{List, ListRow, ListSection};
use crate::ios::segmented_control::SegmentedControl;
use crate::ios::switch::Switch;
use crate::ios::text_field::{TextField, TextFieldStyle};
use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;
use crate::ui::nfc::{self, Availability, Message, NfcError, Record, Tag};

/// One of the app's Universal Links and App Links, so a tap on the tag can open it.
const LINK: &str = "https://ui.hyuskui.com/nfc/42";
const ANDROID_PACKAGE: &str = "com.hyuskui.gallery";

#[derive(Default)]
enum Screen {
    #[default]
    Start,
    Result(Tag),
    Write,
}

#[derive(Default)]
pub struct Tags {
    screen: Screen,
    /// The link and text fields, made at the first render.
    fields: Option<[Entity<TextInput>; 2]>,
    /// 0 writes a link, 1 some text.
    mode: usize,
    /// "Open this app on tap" is on unless turned off.
    plain_link: bool,
    /// What the last scanned tag holds, in bytes.
    capacity: Option<usize>,
    written: bool,
    error: Option<NfcError>,
}

impl Tags {
    fn read(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        let read = nfc::read(cx);
        cx.spawn(async move |this, cx| {
            let result = read.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(tag) => {
                        this.capacity = tag.info.capacity;
                        this.screen = Screen::Result(tag);
                    }
                    Err(NfcError::Cancelled) => {}
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            })
        })
        .detach();
        cx.notify();
    }

    fn write(&mut self, message: Message, cx: &mut Context<Self>) {
        self.error = None;
        self.written = false;
        let write = nfc::write(message, cx);
        cx.spawn(async move |this, cx| {
            let result = write.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(tag) => {
                        this.capacity = tag.info.capacity;
                        this.written = true;
                    }
                    Err(NfcError::Cancelled) => {}
                    Err(error) => {
                        if let NfcError::TooLarge { capacity, .. } = error {
                            this.capacity = Some(capacity);
                        }
                        this.error = Some(error);
                    }
                }
                cx.notify();
            })
        })
        .detach();
        cx.notify();
    }

    /// What Write to Tag writes, or `None` while the field is empty.
    fn message(&self, value: &str) -> Option<Message> {
        let value = value.trim();
        if value.is_empty() {
            None
        } else if self.mode == 1 {
            Some(Message::text(value))
        } else if self.plain_link {
            Some(Message::link(value))
        } else {
            Some(Message::app_link(value, Some(ANDROID_PACKAGE)))
        }
    }

    fn show(&mut self, screen: Screen, cx: &mut Context<Self>) {
        self.screen = screen;
        self.error = None;
        self.written = false;
        cx.notify();
    }
}

impl Render for Tags {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [link, note] = self
            .fields
            .get_or_insert_with(|| {
                [LINK, "Table 12, by the window"].map(|value| {
                    let field = cx.new(|cx| TextInput::new(cx).default_value(value).font_size(px(17.0)).bare());
                    // The size line follows what is typed.
                    cx.observe(&field, |_, _, cx| cx.notify()).detach();
                    field
                })
            })
            .clone();
        if nfc::availability(cx) != Availability::Ready {
            return page(window, cx, false)
                .child(bar("NFC Tags", None))
                .child(message_screen(
                    cx,
                    "NFC isn't available",
                    "This device can't read NFC tags. Reading and writing them needs an iPhone 7 or later.",
                ))
                .into_any_element();
        }

        let theme = cx.theme().clone();
        let error = self.error.as_ref().map(|error| {
            div()
                .px(px(32.0))
                .text_size(px(text::FOOTNOTE))
                .text_center()
                .text_color(system::red())
                .child(SharedString::from(error.to_string()))
        });

        match &self.screen {
            Screen::Start => {
                let gray = theme.foreground.opacity(if is_dark(&theme) { 0.16 } else { 0.07 });
                // Capsules, which `Button` doesn't draw at its large size.
                let capsule = |id: &'static str, label: &'static str| {
                    div()
                        .id(id)
                        .w(px(200.0))
                        .h(px(50.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .text_size(px(text::BODY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .active(|style| style.opacity(0.6))
                        .child(label)
                };
                page(window, cx, false)
                    .child(bar("NFC Tags", None))
                    .child(
                        message_screen(
                            cx,
                            "Read and write tags",
                            "Hold the top of your iPhone near a tag. A tag can hold a link, some text, or a link \
                             that opens this app.",
                        )
                        .child(
                            div()
                                .pt(px(52.0))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(12.0))
                                .child(
                                    capsule("read", "Read Tag")
                                        .bg(system::blue())
                                        .text_color(gpui::white())
                                        .on_click(cx.listener(|this, _, _, cx| this.read(cx))),
                                )
                                .child(
                                    capsule("write", "Write Tag")
                                        .bg(gray)
                                        .text_color(system::blue())
                                        .on_click(cx.listener(|this, _, _, cx| this.show(Screen::Write, cx))),
                                )
                                .children(error),
                        ),
                    )
                    .into_any_element()
            }
            Screen::Result(tag) => {
                let mut section = ListSection::new().footer(describe(tag));
                for (ix, record) in tag.message.records.iter().enumerate() {
                    let (value, label) = summary(record);
                    section = section.row(ListRow::new(("record", ix), value).subtitle(label));
                }
                if tag.message.is_empty() {
                    section = section.row(ListRow::new("blank", "Blank tag").subtitle("Nothing on it yet"));
                }
                // A tag is anyone's input: only web links open, and only on a tap.
                let url = tag
                    .message
                    .link_value()
                    .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
                    .map(str::to_string);
                let open = url.map(|url| action("open", "Open Link").on_click(move |_, _, cx| cx.open_url(&url)));
                let again = action("again", "Scan Again")
                    .style(ButtonStyle::Gray)
                    .on_click(cx.listener(|this, _, _, cx| this.read(cx)));
                let back = cx.listener(|this, _: &gpui::ClickEvent, _, cx| this.show(Screen::Start, cx));
                page(window, cx, true)
                    .child(bar("Tag", Some(leading("done", "Done").on_click(back))))
                    .child(
                        div()
                            .id("records")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(List::new().section(section)),
                    )
                    .child(footer().children(error).children(open).child(again))
                    .into_any_element()
            }
            Screen::Write => {
                let field = if self.mode == 0 { link } else { note };
                let message = self.message(&field.read(cx).text());
                let size = message
                    .as_ref()
                    .and_then(|message| message.size().ok())
                    .map(|size| match self.capacity {
                        Some(capacity) => format!("Uses {size} of {capacity} bytes"),
                        None => format!("Uses {size} bytes"),
                    });
                let select = cx.listener(|this, ix: &usize, _, cx| {
                    this.mode = *ix;
                    this.error = None;
                    this.written = false;
                    cx.notify();
                });
                let toggle = cx.listener(|this, on: &bool, _, cx| {
                    this.plain_link = !on;
                    cx.notify();
                });
                let cancel = cx.listener(|this, _: &gpui::ClickEvent, _, cx| {
                    nfc::cancel(cx);
                    this.show(Screen::Start, cx);
                });
                let write = action("write-tag", "Write to Tag")
                    .disabled(message.is_none())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        // Puts the keyboard away before the sheet comes up.
                        window.blur(cx);
                        if let Some(message) = message.clone() {
                            this.write(message, cx);
                        }
                    }));

                let mut list =
                    List::new().section(ListSection::new().child(TextField::new(field).style(TextFieldStyle::Plain)));
                if self.mode == 0 {
                    list = list.section(
                        ListSection::new()
                            .footer(if self.plain_link {
                                "The tag holds just the link, which opens like any other link."
                            } else {
                                "An iPhone without the app opens the link in Safari; Android opens the app's Play \
                                 Store page."
                            })
                            .row(
                                ListRow::new("open-on-tap", "Open this app on tap")
                                    .trailing(Switch::new("open-switch", !self.plain_link).on_toggle(toggle)),
                            ),
                    );
                }
                let note_line = |line: String| {
                    div()
                        .px(px(32.0))
                        .text_size(px(text::FOOTNOTE))
                        .text_color(theme.muted_foreground)
                        .child(line)
                };
                page(window, cx, true)
                    .child(bar("Write Tag", Some(leading("cancel", "Cancel").on_click(cancel))))
                    .child(
                        div()
                            .id("write-form")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(
                                div().px(px(16.0)).pt(px(8.0)).child(
                                    SegmentedControl::new("kind")
                                        .segment("Link")
                                        .segment("Text")
                                        .selected(self.mode)
                                        .on_select(select),
                                ),
                            )
                            // The list fills a page by default; here the size line follows it.
                            .child(div().flex().flex_col().child(list))
                            .children(size.map(note_line))
                            .children(self.written.then(|| note_line("Tag written".into()))),
                    )
                    .child(footer().children(error).child(write))
                    .into_any_element()
            }
        }
    }
}

/// The screen: grouped gray behind lists, plain behind the start and unavailable screens.
fn page(window: &mut Window, cx: &mut Context<Tags>, grouped: bool) -> Div {
    let insets = safe_area(window, cx);
    // The keyboard covers the bottom of the screen; the buttons there move up with it.
    let bottom = insets.bottom.max(window.insets().ime.bottom);
    let theme = cx.theme();
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(if grouped {
            grouped_background(theme)
        } else {
            theme.background
        })
        .text_color(theme.foreground)
        .pt(insets.top)
        .pb(bottom)
}

/// A navigation bar: a centered title, and a text button on the left.
fn bar(title: &'static str, leading: Option<gpui::Stateful<Div>>) -> Div {
    div()
        .relative()
        .flex_none()
        .h(px(44.0))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(text::BODY))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
        .children(leading.map(|button| button.absolute().left(px(16.0)).top_0().bottom_0()))
}

fn leading(id: &'static str, label: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .font_weight(FontWeight::NORMAL)
        .text_color(system::blue())
        .cursor_pointer()
        .active(|style| style.opacity(0.5))
        .child(label)
}

/// The icon, title and body of the start and unavailable screens, centered.
fn message_screen(cx: &mut Context<Tags>, title: &'static str, body: &'static str) -> Div {
    let muted = cx.theme().muted_foreground;
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .px(px(32.0))
        .pb(px(44.0))
        .child(icon(NFC).size(px(56.0)).text_color(muted))
        .child(
            div()
                .pt(px(16.0))
                .text_size(px(22.0))
                .font_weight(FontWeight::BOLD)
                .text_center()
                .child(title),
        )
        .child(
            div()
                .pt(px(10.0))
                .max_w(px(310.0))
                .text_size(px(text::SUBHEADLINE))
                .line_height(px(20.0))
                .text_center()
                .text_color(muted)
                .child(body),
        )
}

/// The buttons at the bottom of a screen.
fn footer() -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .px(px(24.0))
        .pt(px(8.0))
        .pb(px(8.0))
}

fn action(id: &'static str, label: &'static str) -> Button {
    Button::new(id, label).size(ButtonSize::Large).full_width(true)
}

/// A record as its value and what it is.
fn summary(record: &Record) -> (SharedString, SharedString) {
    match record {
        Record::Link(url) => (url.clone().into(), "Link".into()),
        Record::Text { text, .. } => (text.clone().into(), "Text".into()),
        Record::App(package) if package == ANDROID_PACKAGE => {
            ("hyuskui Gallery, on Android too".into(), "Opens".into())
        }
        Record::App(package) => (package.clone().into(), "Opens".into()),
        Record::Mime { kind, data } => (format!("{} bytes", data.len()).into(), kind.clone().into()),
        Record::Other { payload, .. } => (format!("{} bytes", payload.len()).into(), "Other record".into()),
    }
}

/// "504 bytes, 388 free · Writable", with the chip first where the platform names it.
fn describe(tag: &Tag) -> SharedString {
    let mut parts: Vec<String> = Vec::new();
    parts.extend(tag.info.kind.as_ref().map(|kind| kind.to_string()));
    if let Some(capacity) = tag.info.capacity {
        // A blank tag holds no message, not the three bytes of an empty one.
        let used = if tag.message.is_empty() {
            0
        } else {
            tag.message.size().unwrap_or(0)
        };
        parts.push(format!("{capacity} bytes, {} free", capacity.saturating_sub(used)));
    }
    parts.push(if tag.info.writable { "Writable" } else { "Locked" }.into());
    parts.join(" · ").into()
}
