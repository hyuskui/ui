//! Prompt Input
//!
//! Where the reader writes to the agent: attached files, the message, and a toolbar to attach more,
//! see the model and send. While the reply runs, send turns into stop.
//! @height 280

use std::time::Duration;

use gpui::{div, prelude::*, px, Context, Entity, Subscription, Task, Window};

use crate::icons::{icon, ARROW_UP, FILE_CODE, FILE_TEXT, IMAGE, PAPERCLIP, SPARKLES, SQUARE, X};
use crate::theme::ActiveTheme;
use crate::ui::attachment::{Attachment, AttachmentGroup, AttachmentSize, AttachmentState};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::input::{InputEvent, TextInput};
use crate::ui::input_group::InputGroup;
use crate::ui::marker::Marker;
use crate::ui::spinner::{Spinner, SpinnerSize};
use crate::ui::textarea::Textarea;
use crate::ui::tooltip::Tooltip;

/// Stand-ins for the request: waiting for the first token, then the reply streaming.
const SUBMITTED: Duration = Duration::from_millis(700);
const STREAMING: Duration = Duration::from_millis(2400);
const UPLOAD: Duration = Duration::from_millis(1200);

const PROMPT: &str = "Compare the brief with the schema and list what's missing.";

/// (name, details, icon). The first two start attached; the paperclip adds the next one.
const FILES: [(&str, &str, &[u8]); 4] = [
    ("brief.pdf", "PDF · 1.2 MB", FILE_TEXT),
    ("schema.ts", "TypeScript · 18 KB", FILE_CODE),
    ("mockup.png", "Image · 640 KB", IMAGE),
    ("notes.md", "Markdown · 4 KB", FILE_TEXT),
];

#[derive(Clone, Copy, Default, PartialEq)]
enum Status {
    #[default]
    Ready,
    /// Sent, no reply yet.
    Submitted,
    Streaming,
}

struct File {
    id: usize,
    /// Index into `FILES`.
    kind: usize,
    uploading: bool,
}

#[derive(Default)]
pub struct PromptInputPattern {
    composer: Option<Entity<TextInput>>,
    files: Vec<File>,
    /// Ids are never reused, so each chip keeps its own element state.
    next_id: usize,
    /// The next sample the paperclip attaches.
    next_kind: usize,
    status: Status,
    /// The running request; dropping it is how stop cancels.
    request: Option<Task<()>>,
    uploads: Vec<Task<()>>,
    _change: Option<Subscription>,
}

impl PromptInputPattern {
    fn attach(&mut self, cx: &mut Context<Self>) {
        let id = self.next_id;
        self.next_id += 1;
        let kind = self.next_kind;
        self.next_kind = if kind + 1 < FILES.len() { kind + 1 } else { 2 };
        self.files.push(File {
            id,
            kind,
            uploading: true,
        });
        self.uploads.push(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(UPLOAD).await;
            this.update(cx, |this, cx| {
                if let Some(file) = this.files.iter_mut().find(|file| file.id == id) {
                    file.uploading = false;
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(composer) = self.composer.clone() else {
            return;
        };
        if self.status != Status::Ready || composer.read(cx).text().trim().is_empty() {
            return;
        }
        composer.update(cx, |input, cx| input.set_text("", window, cx));
        self.files.clear();
        self.status = Status::Submitted;
        self.request = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(SUBMITTED).await;
            this.update(cx, |this, cx| {
                this.status = Status::Streaming;
                cx.notify();
            })
            .ok();
            cx.background_executor().timer(STREAMING).await;
            this.update_in(cx, |this, window, cx| this.reset(window, cx)).ok();
        }));
        cx.notify();
    }

    /// Back to the starting prompt and files, so the preview can be sent again.
    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.request = None;
        self.status = Status::Ready;
        if let Some(composer) = self.composer.clone() {
            // The field stays editable during a run; keep anything typed meanwhile.
            if composer.read(cx).text().is_empty() {
                composer.update(cx, |input, cx| input.set_text(PROMPT, window, cx));
            }
        }
        self.files.clear();
        self.uploads.clear();
        self.next_kind = 2;
        for kind in 0..2 {
            self.files.push(File {
                id: self.next_id,
                kind,
                uploading: false,
            });
            self.next_id += 1;
        }
        cx.notify();
    }
}

impl Render for PromptInputPattern {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.composer.is_none() {
            let composer = cx.new(|cx| Textarea::new(cx).multi_line(2).placeholder("Ask anything...").bare());
            // The send button's state follows the text, so re-render on every edit.
            self._change = Some(cx.subscribe(&composer, |_, _, _: &InputEvent, cx| cx.notify()));
            self.composer = Some(composer);
            self.reset(window, cx);
        }
        let Some(composer) = self.composer.clone() else {
            return div();
        };

        let theme = cx.theme();
        let (muted_fg, primary_fg) = (theme.muted_foreground, theme.primary_foreground);
        let busy = self.status != Status::Ready;
        let empty = composer.read(cx).text().trim().is_empty();

        let chips = self
            .files
            .iter()
            .map(|file| {
                let id = file.id;
                let (name, details, data) = FILES[file.kind];
                Attachment::new(("file", id))
                    .size(AttachmentSize::Sm)
                    .title(name)
                    .description(if file.uploading { "Uploading..." } else { details })
                    .state(if file.uploading {
                        AttachmentState::Uploading
                    } else {
                        AttachmentState::Done
                    })
                    .map(|this| {
                        if file.uploading {
                            this.media(Spinner::new().size(SpinnerSize::Sm).color(muted_fg))
                        } else {
                            this.icon(data)
                        }
                    })
                    .action(
                        Button::new(("remove", id), "")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .icon_only()
                            .leading(icon(X).size(px(14.0)).text_color(muted_fg))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.files.retain(|file| file.id != id);
                                cx.notify();
                            })),
                    )
            })
            .collect::<Vec<_>>();
        let has_files = !self.files.is_empty();

        let tools = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                Tooltip::new("attach-tip", "Add files").trigger(
                    Button::new("attach", "")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .icon_only()
                        .disabled(busy)
                        .leading(icon(PAPERCLIP).text_color(muted_fg))
                        .on_click(cx.listener(|this, _, _, cx| this.attach(cx))),
                ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .child(icon(SPARKLES).size(px(14.0)).text_color(muted_fg))
                    .child("Opus 5.5"),
            );

        let (tip, glyph) = match self.status {
            Status::Ready => ("Send", icon(ARROW_UP).text_color(primary_fg).into_any_element()),
            Status::Submitted => (
                "Stop",
                Spinner::new()
                    .size(SpinnerSize::Sm)
                    .color(primary_fg)
                    .into_any_element(),
            ),
            Status::Streaming => (
                "Stop",
                icon(SQUARE).size(px(12.0)).text_color(primary_fg).into_any_element(),
            ),
        };
        let send = Tooltip::new("send-tip", tip).trigger(
            Button::new("send", "")
                .size(ButtonSize::Sm)
                .icon_only()
                .rounded_full()
                .disabled(!busy && empty)
                .leading(glyph)
                .on_click(cx.listener(move |this, _, window, cx| {
                    if busy {
                        this.reset(window, cx);
                    } else {
                        this.send(window, cx);
                    }
                })),
        );

        // Bottom-aligned like a real composer: chips and text grow it upward.
        div()
            .w(px(520.0))
            .h(px(240.0))
            .flex()
            .flex_col()
            .justify_end()
            .gap_3()
            .when(self.status == Status::Streaming, |this| {
                this.child(
                    Marker::new("generating")
                        .icon(Spinner::new().color(muted_fg))
                        .shimmer(true)
                        .child("Generating a reply..."),
                )
            })
            .child(
                InputGroup::new(composer)
                    .when(has_files, |this| {
                        this.block_start(AttachmentGroup::new("files").children(chips))
                    })
                    .block_end(tools)
                    .block_end(send),
            )
    }
}
