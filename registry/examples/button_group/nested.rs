//! Nested
//!
//! Groups inside a group sit side by side with a gap, for clusters of related controls.
//! @order 3

use gpui::{div, prelude::*, px, svg, Context, Entity, Window};

use crate::icons::{AUDIO_LINES, PLUS};
use crate::theme::ActiveTheme;
use crate::ui::button_group::{ButtonGroup, GroupButton};
use crate::ui::input::TextInput;
use crate::ui::input_group::InputGroup;
use crate::ui::tooltip::Tooltip;

#[derive(Default)]
pub struct ButtonGroupNested {
    message: Option<Entity<TextInput>>,
}

impl Render for ButtonGroupNested {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message = self
            .message
            .get_or_insert_with(|| cx.new(|cx| TextInput::new(cx).placeholder("Send a message...").bare()))
            .clone();
        let theme = cx.theme();
        let (fg, muted_fg) = (theme.foreground, theme.muted_foreground);
        ButtonGroup::new("composer")
            .group(
                ButtonGroup::new("attach").child(
                    GroupButton::new("")
                        .icon_only()
                        .leading(svg().data(PLUS).flex_none().size(px(16.0)).text_color(fg)),
                ),
            )
            .group(
                ButtonGroup::new("message").element(div().w(px(212.0)).child(
                    InputGroup::new(message).trailing(
                        Tooltip::new("voice-tip", "Voice Mode")
                            .trigger(svg().data(AUDIO_LINES).flex_none().size(px(16.0)).text_color(muted_fg)),
                    ),
                )),
            )
    }
}
