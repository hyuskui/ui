//! Input Group
//!
//! `rounded_full()` makes pills of a group of groups: an attach button and a message field
//! whose voice button toggles recording.
//! @order 7

use gpui::{div, prelude::*, px, rgb, svg, Context, Entity, Window};

use crate::icons::{AUDIO_LINES, PLUS};
use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::input::TextInput;
use crate::ui::tooltip::Tooltip;

#[derive(Default)]
pub struct ButtonGroupInputGroup {
    message: Option<Entity<TextInput>>,
    voice: bool,
}

impl Render for ButtonGroupInputGroup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message = self
            .message
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).placeholder("Send a message...").bare()))
            .clone();
        let voice = self.voice;
        // The field is off while recording, like the demo's `disabled={voiceEnabled}`.
        message.update(cx, |input, cx| input.set_disabled(voice, cx));
        let theme = cx.theme();
        let (fg, muted, muted_fg, border, ring) =
            (theme.foreground, theme.muted, theme.muted_foreground, theme.border, theme.ring);
        let focused = message.read(cx).is_focused(window);
        // shadcn's orange-100 / orange-700 for the active voice button.
        let (active_bg, active_fg) = (gpui::Hsla::from(rgb(0xffedd5)), gpui::Hsla::from(rgb(0xc2410c)));

        let voice_button = Tooltip::new("voice-tip", "Voice Mode").trigger(
            div()
                .id("voice")
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(24.0))
                .rounded_full()
                .cursor_pointer()
                .when(voice, |this| this.bg(active_bg))
                .when(!voice, |this| this.hover(move |style| style.bg(muted)))
                .child(
                    svg()
                        .data(AUDIO_LINES)
                        .flex_none()
                        .size(px(12.0))
                        .text_color(if voice { active_fg } else { muted_fg }),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.voice = !this.voice;
                    cx.notify();
                })),
        );
        // An `InputGroup` with the group's pill radius: the field, then the voice button.
        let field = div()
            .flex()
            .items_center()
            .w(px(215.0))
            .h(px(32.0))
            .pl(px(10.0))
            .pr(px(4.0))
            .gap_2()
            .rounded_full()
            .border_1()
            .border_color(if focused { ring } else { border })
            .text_sm()
            .child(div().flex_1().min_w_0().child(message))
            .child(voice_button);

        ButtonGroup::new("composer")
            .rounded_full()
            .group(
                ButtonGroup::new("attach").child(
                    GroupButton::new("")
                        .icon_only()
                        .leading(svg().data(PLUS).flex_none().size(px(16.0)).text_color(fg)),
                ),
            )
            .group(ButtonGroup::new("message").element(field))
    }
}
