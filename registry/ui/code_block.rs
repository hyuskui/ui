use std::time::Duration;

use gpui::{
    div, prelude::*, px, svg, App, ClipboardItem, Context, ElementId, Pixels, SharedString, Task,
    Window,
};

use crate::theme::ActiveTheme;

// Lucide icons. GPUI paints SVGs as a mask tinted with the text color.
const COPY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"#;
const CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;
const FILE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>"#;

const MONO: &str = "Geist Mono";
/// Every row gets the same height so blank lines keep their place next to the line numbers.
const LINE_HEIGHT: Pixels = px(20.0);
const COPIED_FOR: Duration = Duration::from_secs(2);
const TAB: &str = "    ";

/// The copy button's "copied" check is a few seconds of feedback the app has no reason to own,
/// and it needs a timer to reset, so it lives here.
#[derive(Default)]
struct CopyState {
    copied: bool,
    reset: Option<Task<()>>,
}

impl CopyState {
    fn copied(&mut self, cx: &mut Context<Self>) {
        self.copied = true;
        cx.notify();
        // Replacing the task drops, and so cancels, the reset from an earlier click.
        self.reset = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            this.update(cx, |state, cx| {
                state.copied = false;
                cx.notify();
            })
            .ok();
        }));
    }
}

/// A framed block of monospace code with an optional filename header, line numbers and a copy
/// button. The text is shown as-is, without syntax highlighting.
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    filename: Option<SharedString>,
    line_numbers: bool,
    copy_button: bool,
}

impl CodeBlock {
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            filename: None,
            line_numbers: false,
            copy_button: true,
        }
    }

    pub fn filename(mut self, filename: impl Into<SharedString>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    pub fn copy_button(mut self, copy_button: bool) -> Self {
        self.copy_button = copy_button;
        self
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| CopyState::default());
        let copied = state.read(cx).copied;
        let theme = cx.theme();

        let copy_button = self.copy_button.then(|| {
            let code = self.code.clone();
            div()
                .id("copy")
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(28.0))
                .rounded(theme.radius)
                .cursor_pointer()
                .hover(|style| style.bg(theme.accent))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                    state.update(cx, |state, cx| state.copied(cx));
                })
                .child(
                    svg()
                        .data(if copied { CHECK } else { COPY })
                        .flex_none()
                        .size(px(14.0))
                        .text_color(theme.muted_foreground),
                )
        });

        let lines: Vec<SharedString> = self
            .code
            .lines()
            .map(|line| SharedString::from(line.replace('\t', TAB)))
            .collect();
        let gutter = self.line_numbers.then(|| {
            div()
                .flex()
                .flex_col()
                .flex_none()
                .items_end()
                .pr_4()
                .text_color(theme.muted_foreground)
                .children((1..=lines.len()).map(|number| {
                    div().h(LINE_HEIGHT).child(SharedString::from(number.to_string()))
                }))
        });
        let text = div()
            .flex()
            .flex_col()
            .flex_none()
            .children(lines.into_iter().map(|line| div().h(LINE_HEIGHT).whitespace_nowrap().child(line)));

        let body = div()
            .id("code")
            .flex()
            .p_4()
            .overflow_x_scroll()
            .font_family(MONO)
            .text_size(px(13.0))
            .line_height(LINE_HEIGHT)
            .text_color(theme.card_foreground)
            .children(gutter)
            .child(text);

        // Without a header the copy button floats over the code's top-right corner.
        let (header, floating_copy) = match self.filename {
            Some(filename) => (
                Some(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .h(px(40.0))
                        .pl_4()
                        .pr(px(6.0))
                        .border_b_1()
                        .border_color(theme.border)
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(svg().data(FILE).flex_none().size(px(14.0)).text_color(theme.muted_foreground))
                        .child(div().flex_1().child(filename))
                        .children(copy_button),
                ),
                None,
            ),
            None => (None, copy_button),
        };

        div()
            .id(self.id)
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .overflow_hidden()
            .children(header)
            .child(body)
            .children(floating_copy.map(|button| div().absolute().top(px(6.0)).right(px(6.0)).child(button)))
    }
}
