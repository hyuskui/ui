//! A one-time-code field: N single-character slots that fill left to right.
//!
//! It is one text field drawn as slots (the model of the `input-otp` library shadcn/ui uses),
//! not N separate inputs, so typing auto-advances, Backspace steps back and pasting a whole
//! code fills every slot without any focus juggling. Like `TextInput` it is stateful:
//!
//! ```ignore
//! let code = cx.new(|cx| InputOtp::new(6, cx).group_size(3));
//! cx.subscribe(&code, |this, _, event: &OtpEvent, cx| { /* OtpEvent::Complete(code) */ }).detach();
//! ```

use std::{ops::Range, time::Duration};

use gpui::{
    canvas, deferred, div, prelude::*, px, App, Bounds, ClipboardItem, Context,
    ElementInputHandler, EntityInputHandler, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    MouseButton, MouseDownEvent, Pixels, Point, SharedString, Task, UTF16Selection, Window,
};

use crate::theme::ActiveTheme;

const BLINK_INTERVAL: Duration = Duration::from_millis(500);
const SLOT_SIZE: Pixels = px(36.);

#[derive(Clone, Debug, PartialEq)]
pub enum OtpEvent {
    Change(SharedString),
    /// Every slot is filled.
    Complete(SharedString),
}

pub struct InputOtp {
    focus_handle: FocusHandle,
    length: usize,
    // Only ASCII is accepted, so byte, char and UTF-16 offsets are all the same.
    value: String,
    group_size: Option<usize>,
    alphanumeric: bool,
    disabled: bool,
    invalid: bool,
    caret_visible: bool,
    blink_task: Option<Task<()>>,
}

impl InputOtp {
    pub fn new(length: usize, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            length: length.max(1),
            value: String::new(),
            group_size: None,
            alphanumeric: false,
            disabled: false,
            invalid: false,
            caret_visible: true,
            blink_task: None,
        }
    }

    /// Splits the slots into groups of `size` with a dash between them, e.g. 3 for `123-456`.
    pub fn group_size(mut self, size: usize) -> Self {
        self.group_size = (size > 0).then_some(size);
        self
    }

    /// Accepts letters as well as digits.
    pub fn alphanumeric(mut self) -> Self {
        self.alphanumeric = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn value(&self) -> SharedString {
        self.value.clone().into()
    }

    pub fn is_complete(&self) -> bool {
        self.value.len() == self.length
    }

    pub fn set_value(&mut self, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.splice(0..self.value.len(), value, window, cx);
    }

    pub fn set_invalid(&mut self, invalid: bool, cx: &mut Context<Self>) {
        if self.invalid != invalid {
            self.invalid = invalid;
            cx.notify();
        }
    }

    fn accepts(&self, ch: char) -> bool {
        if self.alphanumeric {
            ch.is_ascii_alphanumeric()
        } else {
            ch.is_ascii_digit()
        }
    }

    /// Replaces `range` with the accepted characters of `text`, dropping whatever doesn't fit.
    fn splice(&mut self, range: Range<usize>, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let was_complete = self.is_complete();
        let range = self.clamp(&range);
        let accepted: String = text.chars().filter(|&ch| self.accepts(ch)).collect();
        self.value.replace_range(range, &accepted);
        self.value.truncate(self.length);

        window.notify_text_input_changed(&self.focus_handle);
        self.restart_blink(cx);
        cx.emit(OtpEvent::Change(self.value()));
        if self.is_complete() && !was_complete {
            cx.emit(OtpEvent::Complete(self.value()));
        }
        cx.notify();
    }

    fn restart_blink(&mut self, cx: &mut Context<Self>) {
        self.caret_visible = true;
        self.blink_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(BLINK_INTERVAL).await;
                let alive = this.update(cx, |this, cx| {
                    this.caret_visible = !this.caret_visible;
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        }));
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        let secondary = event.keystroke.modifiers.secondary(cx);
        let handled = match event.keystroke.key.as_str() {
            "backspace" => {
                let end = self.value.len();
                let start = if secondary { 0 } else { end.saturating_sub(1) };
                self.splice(start..end, "", window, cx);
                true
            }
            "c" if secondary => {
                cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                true
            }
            // On the web the clipboard can't be read synchronously; the browser's `paste`
            // event reaches `EntityInputHandler::paste` instead.
            "v" if secondary => match cx.read_from_clipboard().and_then(|item| item.text()) {
                Some(text) => {
                    self.set_value(&text, window, cx);
                    true
                }
                None => false,
            },
            _ => false,
        };
        if handled {
            cx.stop_propagation();
        }
    }

    fn on_mouse_down(&mut self, _: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        window.request_virtual_keyboard();
    }

    fn clamp(&self, range: &Range<usize>) -> Range<usize> {
        let end = range.end.min(self.value.len());
        range.start.min(end)..end
    }
}

impl EventEmitter<OtpEvent> for InputOtp {}

impl Focusable for InputOtp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

/// The caret always sits after the last filled slot, so the handler only ever appends,
/// deletes from the end, or replaces the whole code on paste.
impl EntityInputHandler for InputOtp {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.clamp(&range);
        actual_range.replace(range.clone());
        Some(self.value[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let end = self.value.len();
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _window: &mut Window, _cx: &mut Context<Self>) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {}

    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = item.text() {
            self.set_value(&text, window, cx);
        }
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let end = self.value.len();
        self.splice(range.unwrap_or(end..end), text, window, cx);
    }

    // Codes are digits or ASCII letters, which no IME composes; committed text still arrives
    // through `replace_text_in_range`.
    fn replace_and_mark_text_in_range(
        &mut self,
        _range: Option<Range<usize>>,
        _new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
    }

    fn bounds_for_range(
        &mut self,
        _range: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.value.len())
    }

    fn text_length_utf16(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> Option<usize> {
        Some(self.value.len())
    }

    fn accepts_text_input(&self, _window: &mut Window, _cx: &mut Context<Self>) -> bool {
        !self.disabled
    }
}

impl Render for InputOtp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus_handle.is_focused(window);
        if focused && !self.disabled {
            if self.blink_task.is_none() {
                self.restart_blink(cx);
            }
        } else {
            self.blink_task = None;
        }

        let theme = cx.theme();
        let radius = theme.radius;
        let active = focused.then(|| self.value.len().min(self.length - 1));
        let group_size = self.group_size.unwrap_or(self.length);
        let ring = if self.invalid {
            theme.destructive.opacity(0.2)
        } else {
            theme.ring.opacity(0.5)
        };

        let slot = |ix: usize| {
            let first = ix % group_size == 0;
            let last = ix % group_size == group_size - 1 || ix == self.length - 1;
            let is_active = active == Some(ix);
            let digit = self.value.get(ix..ix + 1).map(|ch| SharedString::from(ch.to_string()));
            let show_caret = is_active && digit.is_none() && self.caret_visible;
            let border = match (self.invalid, is_active) {
                (true, _) => theme.destructive,
                (false, true) => theme.ring,
                (false, false) => theme.input,
            };

            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size(SLOT_SIZE)
                .bg(theme.background)
                .border_y_1()
                .border_r_1()
                .when(first, |this| {
                    this.border_l_1().rounded_tl(theme.radius).rounded_bl(theme.radius)
                })
                .when(last, |this| this.rounded_tr(theme.radius).rounded_br(theme.radius))
                .border_color(border)
                // Deferred so the ring paints above the neighbouring slots (shadcn's `z-10`);
                // it sits just outside the slot's 1px border.
                .when(is_active, |this| {
                    this.child(deferred(
                        div()
                            .absolute()
                            .top(px(-4.))
                            .left(px(-4.))
                            .right(px(-4.))
                            .bottom(px(-4.))
                            .border(px(3.))
                            .border_color(ring)
                            .when(first, |this| {
                                this.rounded_tl(radius + px(3.)).rounded_bl(radius + px(3.))
                            })
                            .when(last, |this| {
                                this.rounded_tr(radius + px(3.)).rounded_br(radius + px(3.))
                            }),
                    ))
                })
                .text_sm()
                .text_color(theme.foreground)
                .children(digit)
                .when(show_caret, |this| {
                    this.child(div().w(px(1.)).h(px(16.)).bg(theme.foreground))
                })
        };

        let entity = cx.entity();
        let focus_handle = self.focus_handle.clone();
        let mut row = div().relative().flex().items_center().gap_2();
        let mut start = 0;
        while start < self.length {
            let end = (start + group_size).min(self.length);
            if start > 0 {
                row = row.child(div().text_color(theme.muted_foreground).child("-"));
            }
            row = row.child(div().flex().items_center().children((start..end).map(slot)));
            start = end;
        }

        row.key_context("InputOtp")
            .track_focus(&self.focus_handle)
            .when(self.disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!self.disabled, |this| {
                this.cursor_text()
                    .on_key_down(cx.listener(Self::on_key_down))
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            })
            // Registers this entity as the window's text input while it has focus; the slots
            // themselves are plain divs.
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        window.handle_input(
                            &focus_handle,
                            ElementInputHandler::new(bounds, entity.clone()),
                            cx,
                        );
                    },
                )
                .absolute()
                .size_full(),
            )
    }
}
