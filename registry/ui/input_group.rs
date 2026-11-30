use gpui::{
    div, point, prelude::*, px, AnyElement, App, BoxShadow, Entity, Focusable, MouseButton, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::input::TextInput;

/// A text input with addons (prefix text, a unit, a shortcut hint, a button) inside one border.
///
/// Create the input with `.bare()` so the group draws the border and focus ring around
/// everything: `InputGroup::new(cx.new(|cx| TextInput::new(cx).bare())).leading("https://")`.
#[derive(IntoElement)]
pub struct InputGroup {
    input: Entity<TextInput>,
    leading: Vec<AnyElement>,
    trailing: Vec<AnyElement>,
}

impl InputGroup {
    pub fn new(input: Entity<TextInput>) -> Self {
        Self {
            input,
            leading: Vec::new(),
            trailing: Vec::new(),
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
}

impl RenderOnce for InputGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input = self.input.read(cx);
        let focused = input.is_focused(window);
        let (invalid, disabled) = (input.is_invalid(), input.is_disabled());
        let focus_handle = input.focus_handle(cx);
        let theme = cx.theme();

        let border = if invalid {
            theme.destructive
        } else if focused {
            theme.ring
        } else {
            theme.input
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

        div()
            .flex()
            .items_center()
            .w_full()
            .h(px(36.))
            .rounded(theme.radius)
            .border_1()
            .border_color(border)
            // GPUI shadows fill the whole shape; the opaque background keeps the ring outside.
            .bg(theme.background)
            .map(|this| {
                if focused {
                    this.shadow(vec![BoxShadow {
                        color: ring,
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(3.),
                        inset: false,
                    }])
                } else {
                    this.shadow_xs()
                }
            })
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            // Clicking an addon focuses the field, as with a `<label>` around an `<input>`.
            .when(!disabled, |this| {
                this.cursor_text()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.focus(&focus_handle, cx);
                    })
            })
            .when(has_leading, |this| this.child(addon().pl_3().children(self.leading)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .pl(if has_leading { px(8.) } else { px(12.) })
                    .pr(if has_trailing { px(8.) } else { px(12.) })
                    .child(self.input),
            )
            .when(has_trailing, |this| this.child(addon().pr_3().children(self.trailing)))
    }
}
