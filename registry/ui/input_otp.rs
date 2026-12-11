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
    canvas, deferred, div, prelude::*, px, svg, Animation, AnimationExt, App, Bounds, ClipboardItem,
    Context, ElementId, ElementInputHandler, EntityInputHandler, EventEmitter, FocusHandle, Focusable,
    KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, SharedString, SpringAnimation,
    SpringConfig, Task, UTF16Selection, Window,
};

use crate::icons::MINUS;
use crate::theme::ActiveTheme;

/// shadcn's `caret-blink`: visible, fade out by 20%, hidden until 50%, back by 70%.
const CARET_BLINK: Duration = Duration::from_millis(1250);
/// Each fade takes a fifth of the blink; the caret holds still in between.
const CARET_FADE: Duration = Duration::from_millis(250);
/// Critically damped and quick (~150ms), like the CSS transition on shadcn's slots.
const SLOT_SPRING: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);
/// shadcn's nova slot: `size-8`.
const SLOT_SIZE: Pixels = px(32.);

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
    slot_size: Option<(Pixels, Pixels)>,
    slot_text_size: Option<Pixels>,
    separator_gap: Pixels,
    /// Wakes every half blink to flip the caret, and only while a caret shows.
    blink_task: Option<Task<()>>,
    /// Counts half blinks; each one gets its own short fade, keyed by this.
    blink_step: u64,
    /// Whether the current half blink fades the caret out (else in).
    blink_out: bool,
    /// The value length the blink started at, so typing restarts it.
    blink_for: usize,
}

impl InputOtp {
    pub fn new(length: usize, cx: &mut Context<Self>) -> Self {
        Self {
            // A tab stop, so Tab and Shift-Tab reach it in a form.
            focus_handle: cx.focus_handle().tab_stop(true),
            length: length.max(1),
            value: String::new(),
            group_size: None,
            alphanumeric: false,
            disabled: false,
            invalid: false,
            slot_size: None,
            slot_text_size: None,
            separator_gap: px(0.),
            blink_task: None,
            blink_step: 0,
            blink_out: true,
            blink_for: 0,
        }
    }

    /// Larger (or smaller) slots than the default 32px squares, with their own text size, like
    /// shadcn's form example (`h-12 w-11 text-xl`: 44 by 48 with 20px digits).
    pub fn slot_size(mut self, width: Pixels, height: Pixels, text_size: Pixels) -> Self {
        self.slot_size = Some((width, height));
        self.slot_text_size = Some(text_size);
        self
    }

    /// Space on each side of the separator between groups; none by default.
    pub fn separator_gap(mut self, gap: Pixels) -> Self {
        self.separator_gap = gap;
        self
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
        self.focus_handle = self.focus_handle.tab_stop(!disabled);
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Initial code. Characters the field doesn't accept are dropped (so call it after
    /// `alphanumeric` for letters), and it is cut to `length`.
    pub fn default_value(mut self, value: &str) -> Self {
        self.value = value.chars().filter(|&ch| self.accepts(ch)).take(self.length).collect();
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
        cx.emit(OtpEvent::Change(self.value()));
        if self.is_complete() && !was_complete {
            cx.emit(OtpEvent::Complete(self.value()));
        }
        cx.notify();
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
        let focused = self.focus_handle.is_focused(window) && !self.disabled;

        let theme = cx.theme();
        let dark = theme.background.l < 0.5;
        let radius = theme.radius_lg();
        let active = focused.then(|| self.value.len().min(self.length - 1));
        let group_size = self.group_size.unwrap_or(self.length);
        let ring = if self.invalid {
            theme.destructive.opacity(if dark { 0.4 } else { 0.2 })
        } else {
            theme.ring.opacity(0.5)
        };
        let (idle_border, active_border) = if self.invalid {
            (theme.destructive, theme.destructive)
        } else {
            (theme.input, theme.ring)
        };
        // Transparent in light mode, `dark:bg-input/30`.
        let (background, foreground) = (
            if dark { theme.input.opacity(0.3) } else { gpui::transparent_black() },
            theme.foreground,
        );
        let invalid = self.invalid;
        let (slot_width, slot_height) = self.slot_size.unwrap_or((SLOT_SIZE, SLOT_SIZE));
        let slot_text_size = self.slot_text_size;
        // The caret shows in the active slot until every slot is filled. Rather than a repeating
        // animation, which would redraw the window every frame, a timer flips it each half blink
        // and only the fades animate. Typing restarts the blink so the caret shows right away.
        let caret_shown = active.is_some() && self.value.len() < self.length;
        if !caret_shown {
            self.blink_task = None;
        } else if self.blink_task.is_none() || self.blink_for != self.value.len() {
            self.blink_for = self.value.len();
            self.blink_step += 1;
            self.blink_out = true;
            self.blink_task = Some(cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(CARET_BLINK / 2).await;
                let alive = this.update(cx, |this, cx| {
                    this.blink_step += 1;
                    this.blink_out = !this.blink_out;
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }));
        }
        let (caret_step, caret_out) = (self.blink_step, self.blink_out);

        let slot = |ix: usize| {
            let first = ix % group_size == 0;
            let last = ix % group_size == group_size - 1 || ix == self.length - 1;
            let is_active = active == Some(ix);
            let digit = self.value.get(ix..ix + 1).map(|ch| SharedString::from(ch.to_string()));
            let show_caret = is_active && digit.is_none();

            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w(slot_width)
                .h(slot_height)
                .bg(background)
                .border_y_1()
                .border_r_1()
                .when(first, |this| this.border_l_1().rounded_tl(radius).rounded_bl(radius))
                .when(last, |this| this.rounded_tr(radius).rounded_br(radius))
                .map(|this| match slot_text_size {
                    Some(size) => this.text_size(size),
                    None => this.text_sm(),
                })
                .text_color(foreground)
                .children(digit)
                .when(show_caret, |this| {
                    this.child(
                        div()
                            .w(px(1.))
                            .h(px(16.))
                            .bg(foreground)
                            .with_animation(
                                ElementId::NamedInteger("caret".into(), caret_step),
                                Animation::new(CARET_FADE),
                                move |caret, t| caret.opacity(caret_fade(t, caret_out)),
                            ),
                    )
                })
                // The border and ring ease in and out as the active slot moves.
                .with_spring(
                    ("slot-active", ix),
                    SpringAnimation::new(SLOT_SPRING).to(is_active),
                    move |this, phase| {
                        let amount = phase.interpolate_clamped(0.0, 1.0);
                        let this = this.border_color(phase.interpolate_clamped(idle_border, active_border));
                        if amount <= 0.01 {
                            return this;
                        }
                        // Deferred so the ring paints above the neighbouring slots (shadcn's
                        // `z-10`); it sits just outside the slot's 1px border.
                        this.child(deferred(
                            div()
                                .absolute()
                                .top(px(-4.))
                                .left(px(-4.))
                                .right(px(-4.))
                                .bottom(px(-4.))
                                .border(px(3.))
                                .border_color(ring.opacity(amount))
                                .when(first, |this| {
                                    this.rounded_tl(radius + px(3.)).rounded_bl(radius + px(3.))
                                })
                                .when(last, |this| {
                                    this.rounded_tr(radius + px(3.)).rounded_br(radius + px(3.))
                                }),
                        ))
                    },
                )
        };

        let entity = cx.entity();
        let focus_handle = self.focus_handle.clone();
        let mut row = div().relative().flex().items_center();
        let mut start = 0;
        while start < self.length {
            let end = (start + group_size).min(self.length);
            if start > 0 {
                // `InputOTPSeparator`: a 16px minus.
                row = row.child(
                    div()
                        .flex()
                        .items_center()
                        .mx(self.separator_gap)
                        .child(svg().data(MINUS).size(px(16.)).text_color(foreground)),
                );
            }
            // An invalid group draws shadcn's `has-aria-invalid:ring-3` around all its slots.
            row = row.child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .children((start..end).map(slot))
                    .when(invalid, |this| {
                        this.child(
                            div()
                                .absolute()
                                .top(px(-3.))
                                .left(px(-3.))
                                .right(px(-3.))
                                .bottom(px(-3.))
                                .rounded(radius + px(3.))
                                .border(px(3.))
                                .border_color(ring),
                        )
                    }),
            );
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

/// Opacity at `t` (0..1) through one fade of shadcn's caret-blink keyframes, eased out.
fn caret_fade(t: f32, out: bool) -> f32 {
    let eased = 1.0 - (1.0 - t) * (1.0 - t);
    if out { 1.0 - eased } else { eased }
}
