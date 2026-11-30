use std::time::Duration;

use gpui::{div, prelude::*, px, svg, Context, Entity, Task, Window};

use crate::theme::ActiveTheme;
use crate::ui::attachment::{Attachment, AttachmentGroup, AttachmentState};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::input::TextInput;
use crate::ui::spinner::Spinner;

// Lucide icons.
const FILE_TEXT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/></svg>"#;
const FILE_CODE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 12.5 8 15l2 2.5"/><path d="m14 12.5 2 2.5-2 2.5"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7z"/></svg>"#;
const FILE_VIDEO: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="m10 11 5 3-5 3v-6Z"/></svg>"#;
const X: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#;
const RETRY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"/><path d="M16 16h5v-5"/></svg>"#;
const ARROW_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 12 7-7 7 7"/><path d="M12 19V5"/></svg>"#;

/// Stands in for the time a real upload takes.
const UPLOAD_TIME: Duration = Duration::from_millis(2500);

struct File {
    id: usize,
    name: &'static str,
    details: &'static str,
    icon: &'static [u8],
    state: AttachmentState,
}

#[derive(Default)]
pub struct AttachmentDemo {
    files: Vec<File>,
    composer: Option<Entity<TextInput>>,
    uploads: Vec<Task<()>>,
}

impl AttachmentDemo {
    fn upload(&mut self, id: usize, cx: &mut Context<Self>) {
        if let Some(file) = self.files.iter_mut().find(|file| file.id == id) {
            file.state = AttachmentState::Uploading;
        }
        self.uploads.push(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(UPLOAD_TIME).await;
            this.update(cx, |this, cx| {
                if let Some(file) = this.files.iter_mut().find(|file| file.id == id) {
                    file.state = AttachmentState::Done;
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for AttachmentDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.composer.is_none() {
            self.composer = Some(cx.new(|cx| {
                TextInput::new(cx)
                    .placeholder("Ask about these files...")
                    .bare()
            }));
            self.files = vec![
                File {
                    id: 0,
                    name: "q3-sales.pdf",
                    details: "PDF · 2.4 MB",
                    icon: FILE_TEXT,
                    state: AttachmentState::Done,
                },
                File {
                    id: 1,
                    name: "schema.ts",
                    details: "TypeScript · 18 KB",
                    icon: FILE_CODE,
                    state: AttachmentState::Done,
                },
                File {
                    id: 2,
                    name: "demo.mov",
                    details: "Upload failed",
                    icon: FILE_VIDEO,
                    state: AttachmentState::Error,
                },
            ];
            self.upload(1, cx);
        }
        let theme = cx.theme();
        let (muted_fg, primary_fg) = (theme.muted_foreground, theme.primary_foreground);
        let icon = |data: &'static [u8], color| svg().data(data).size(px(14.0)).text_color(color);

        let attachments = self.files.iter().map(|file| {
            let id = file.id;
            let uploading = file.state == AttachmentState::Uploading;
            let failed = file.state == AttachmentState::Error;
            let attachment = Attachment::new(("file", id))
                .title(file.name)
                .description(if uploading {
                    "Uploading..."
                } else {
                    file.details
                })
                .state(file.state)
                .map(|this| {
                    if uploading {
                        this.media(Spinner::new().color(muted_fg))
                    } else {
                        this.icon(file.icon)
                    }
                });
            let attachment = if failed {
                attachment.action(
                    Button::new(("retry", id), "")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .icon_only()
                        .leading(icon(RETRY, muted_fg))
                        .on_click(cx.listener(move |this, _, _, cx| this.upload(id, cx))),
                )
            } else {
                attachment
            };
            attachment.action(
                Button::new(("remove", id), "")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .icon_only()
                    .leading(icon(X, muted_fg))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.files.retain(|file| file.id != id);
                        cx.notify();
                    })),
            )
        });

        let composer = self.composer.clone();
        div()
            .w(px(648.0))
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded(theme.radius + px(4.0))
            .border_1()
            .border_color(theme.input)
            .bg(theme.background)
            .shadow_xs()
            .child(AttachmentGroup::new("files").children(attachments))
            .when(self.files.is_empty(), |this| {
                this.child(
                    div()
                        .text_sm()
                        .text_color(muted_fg)
                        .child("No files attached."),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().children(composer))
                    .child(
                        Button::new("send", "")
                            .size(ButtonSize::Sm)
                            .icon_only()
                            .rounded_full()
                            .leading(icon(ARROW_UP, primary_fg)),
                    ),
            )
    }
}
