use std::sync::Arc;

use gpui::{
    div, point, prelude::*, px, AnimationExt, AnyElement, App, BoxShadow, ElementId, Entity,
    Focusable, MouseButton, SpringAnimation, SpringConfig, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;

/// shadcn's 150ms `transition-[color,box-shadow]` as a critically damped spring.
const FOCUS_SPRING: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);

/// A text input with addons (prefix text, a unit, a shortcut hint, a button) inside one border.
///
/// Create the input with `.bare()` so the group draws the border and focus ring around
/// everything: `InputGroup::new(cx.new(|cx| TextInput::new(cx).bare())).leading("https://")`.
#[derive(IntoElement)]
pub struct InputGroup {
    input: Entity<TextInput>,
    leading: Vec<AnyElement>,
    trailing: Vec<AnyElement>,
    block_start: Vec<AnyElement>,
    block_end: Vec<AnyElement>,
}

impl InputGroup {
    pub fn new(input: Entity<TextInput>) -> Self {
        Self {
            input,
            leading: Vec::new(),
            trailing: Vec::new(),
            block_start: Vec::new(),
            block_end: Vec::new(),
        }
    }

    /// Placed before the text, in muted color.
    pub fn leading(mut self, addon: impl IntoElement) -> Self {
        self.leading.push(addon.into_any_element());
        self
    }

    /// Placed after the text, in muted color.
    pub fn trailing(mut self, addon: impl IntoElement) -> Self {
        self.trailing.push(addon.into_any_element());
        self
    }

    /// A full-width row above the input, such as a file name or a label with actions. With a
    /// block addon the group grows to fit, so it suits a multi-line input like a `Textarea`.
    pub fn block_start(mut self, addon: impl IntoElement) -> Self {
        self.block_start.push(addon.into_any_element());
        self
    }

    /// A full-width row below the input, such as a character count or a submit button.
    pub fn block_end(mut self, addon: impl IntoElement) -> Self {
        self.block_end.push(addon.into_any_element());
        self
    }
}

impl RenderOnce for InputGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input = self.input.read(cx);
        let focused = input.is_focused(window);
        let (invalid, disabled) = (input.is_invalid(), input.is_disabled());
        let focus_handle = input.focus_handle(cx);
        // The group has no id of its own, so its focus spring is keyed by the input it wraps.
        let spring_id = ElementId::NamedChild(
            Arc::new(ElementId::View(self.input.entity_id())),
            "input-group-focus".into(),
        );
        let theme = cx.theme();

        let (idle_border, focus_border) = if invalid {
            (theme.destructive, theme.destructive)
        } else {
            (theme.input, theme.ring)
        };
        let ring = if invalid {
            theme.destructive.opacity(0.2)
        } else {
            theme.ring.opacity(0.5)
        };
        let has_leading = !self.leading.is_empty();
        let has_trailing = !self.trailing.is_empty();
        let addon = || {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .text_sm()
                .text_color(theme.muted_foreground)
        };

        let has_block = !self.block_start.is_empty() || !self.block_end.is_empty();
        let block = || addon().w_full().px_3().justify_between();
        let row = div()
            .flex()
            .items_center()
            .w_full()
            // 36px with the border; a minimum rather than a fixed height, so a multi-line
            // input can grow inside a group with block addons.
            .min_h(px(34.))
            .when(has_leading, |this| this.child(addon().pl_3().children(self.leading)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(has_block, |this| this.py_2())
                    .pl(if has_leading { px(8.) } else { px(12.) })
                    .pr(if has_trailing { px(8.) } else { px(12.) })
                    .child(self.input),
            )
            .when(has_trailing, |this| this.child(addon().pr_3().children(self.trailing)));

        div()
            .flex()
            .flex_col()
            .w_full()
            // Without block addons the group keeps its fixed 36px height, like a plain input.
            .when(!has_block, |this| this.h(px(36.)))
            .rounded(theme.radius)
            .border_1()
            // GPUI shadows fill the whole shape; the opaque background keeps the ring outside.
            .bg(theme.background)
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            // Clicking an addon focuses the field, as with a `<label>` around an `<input>`.
            .when(!disabled, |this| {
                this.cursor_text()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.focus(&focus_handle, cx);
                    })
            })
            .when(!self.block_start.is_empty(), |this| {
                this.child(block().pt_3().children(self.block_start))
            })
            .child(row)
            .when(!self.block_end.is_empty(), |this| {
                this.child(block().pb_3().children(self.block_end))
            })
            // The border color and focus ring ease in and out, like a lone `TextInput`.
            .with_spring(
                spring_id,
                SpringAnimation::new(FOCUS_SPRING).to(focused && !disabled),
                move |this, phase| {
                    let amount = phase.interpolate_clamped(0.0, 1.0);
                    let border = phase.interpolate_clamped(idle_border, focus_border);
                    let this = this.border_color(border);
                    if amount <= 0.01 {
                        return this.shadow_xs();
                    }
                    this.shadow(vec![BoxShadow {
                        color: ring.opacity(amount),
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(3.) * amount,
                        inset: false,
                    }])
                },
            )
    }
}
