use std::sync::Arc;

use gpui::{
    div, point, prelude::*, px, AnimationExt, AnyElement, App, BoxShadow, ElementId, Entity, FontWeight,
    Focusable, MouseButton, Pixels, SpringAnimation, SpringConfig, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::input::{focus_ring, InputStyle, TextInput};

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
    divided: bool,
    min_height: Option<Pixels>,
}

impl InputGroup {
    pub fn new(input: Entity<TextInput>) -> Self {
        Self {
            input,
            leading: Vec::new(),
            trailing: Vec::new(),
            block_start: Vec::new(),
            block_end: Vec::new(),
            divided: false,
            min_height: None,
        }
    }

    /// The least height of a multi-line input, padding included; 64px by default
    /// (`min-h-16`). shadcn's code editor example uses 200px.
    pub fn min_height(mut self, height: impl Into<Pixels>) -> Self {
        self.min_height = Some(height.into());
        self
    }

    /// Draws a line between the block addons and the input, like shadcn's `border-b` on a
    /// header addon and `border-t` on a footer. Each divided addon gets 8px on both sides.
    pub fn divided(mut self) -> Self {
        self.divided = true;
        self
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
        let (invalid, disabled, multi_line) = (input.is_invalid(), input.is_disabled(), input.is_multi_line());
        // The group draws the frame. A field made without `bare()` would draw its own border
        // too, a second outline that reads as a divider before a trailing addon.
        if !input.is_bare() {
            self.input.update(cx, |input, _| input.set_bare(true));
        }
        let input = self.input.read(cx);
        // A group follows its input's style: `TextInput::style(InputStyle::NewYork)` gives
        // new-york-v4's 36px, `rounded-md`, 12px-padded group with a `shadow-xs`.
        let new_york = input.input_style() == InputStyle::NewYork;
        // rhea's group: an `input/50` pill (`rounded-2xl`), 32px, with a transparent border that
        // turns `border-ring` with a `ring/30` ring on focus.
        let rhea = input.input_style() == InputStyle::Rhea;
        let focus_handle = input.focus_handle(cx);
        // The group has no id of its own, so its focus spring is keyed by the input it wraps.
        let spring_id = ElementId::NamedChild(
            Arc::new(ElementId::View(self.input.entity_id())),
            "input-group-focus".into(),
        );
        let theme = cx.theme();
        let dark = theme.background.l < 0.5;

        // shadcn's nova group: `border-input`, and when the control is focused `border-ring`
        // with a 3px ring of `ring/50`. An invalid control turns both destructive.
        let (idle_border, focus_border) = if invalid {
            (theme.destructive, theme.destructive)
        } else if rhea {
            (gpui::transparent_black(), theme.ring)
        } else {
            (theme.input, theme.ring)
        };
        let ring = if invalid {
            theme.destructive.opacity(if dark { 0.4 } else { 0.2 })
        } else if rhea {
            theme.ring.opacity(0.3)
        } else {
            theme.ring.opacity(0.5)
        };
        // Transparent in light mode, `dark:bg-input/30`; `bg-input/50` (`/80` dark) disabled.
        let fill = if rhea {
            theme.input.opacity(theme.input.a * 0.5)
        } else if disabled && !new_york {
            theme.input.opacity(if dark { 0.8 } else { 0.5 })
        } else if dark {
            theme.input.opacity(0.3)
        } else if new_york {
            // Opaque under the `shadow-xs`, which GPUI paints across the whole shape.
            theme.background
        } else {
            gpui::transparent_black()
        };
        let radius = if new_york {
            theme.radius_md()
        } else if rhea {
            theme.radius_2xl()
        } else {
            theme.radius_lg()
        };
        let (height, pad_side, pad_addon) = if new_york { (px(36.), px(12.), px(8.)) } else { (px(32.), px(10.), px(6.)) };
        let muted_fg = theme.muted_foreground;
        let has_leading = !self.leading.is_empty();
        let has_trailing = !self.trailing.is_empty();
        let has_block_start = !self.block_start.is_empty();
        let has_block_end = !self.block_end.is_empty();
        let has_block = has_block_start || has_block_end;
        let (divided, border) = (self.divided, theme.border);

        // `InputGroupAddon`: muted, medium 14px text with 6px above and below.
        let addon = || {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .py(px(6.))
                .text_sm()
                .line_height(px(20.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(muted_fg)
        };
        // A block addon is a full-width row; put `div().flex_1()` before an item to push it to
        // the end, like shadcn's `ml-auto`.
        let block = || addon().w_full().px(pad_side).justify_start();

        // The control's padding: 10px at its sides, 6px next to an inline addon. A single line
        // has 4px above and below, 12px on the side facing a block addon; a textarea has 8px
        // and at least 64px of height (`min-h-16`).
        let (pad_top, pad_bottom) = if multi_line {
            (px(8.), px(8.))
        } else {
            (
                if has_block_end { px(12.) } else { px(4.) },
                if has_block_start { px(12.) } else { px(4.) },
            )
        };
        let control = div()
            .flex_1()
            .min_w_0()
            .pl(if has_leading { pad_addon } else { pad_side })
            .pr(if has_trailing { pad_addon } else { pad_side })
            .pt(pad_top)
            .pb(pad_bottom)
            .when(multi_line, |this| this.min_h(self.min_height.unwrap_or(px(64.))))
            .child(self.input);
        let row = div()
            .flex()
            .items_center()
            .w_full()
            // The group's height with the border.
            .min_h(height - px(2.))
            .when(has_leading, |this| this.child(addon().pl(if new_york { px(12.) } else { px(8.) }).children(self.leading)))
            .child(control)
            .when(has_trailing, |this| this.child(addon().pr(if new_york { px(12.) } else { px(8.) }).children(self.trailing)));

        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            // Without block addons or a textarea the group is 32px tall, like a plain input, or
            // taller when the input's `font_size` needs it.
            .when(!has_block && !multi_line, |this| this.min_h(height))
            .rounded(radius)
            .border_1()
            .bg(fill)
            .when(new_york && !dark, |this| {
                this.shadow(vec![BoxShadow {
                    color: gpui::black().opacity(0.05),
                    offset: point(px(0.), px(1.)),
                    blur_radius: px(2.),
                    spread_radius: px(0.),
                    inset: false,
                }])
            })
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            // Clicking an addon focuses the field, as with a `<label>` around an `<input>`.
            .when(!disabled, |this| {
                this.cursor_text()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.focus(&focus_handle, cx);
                    })
            })
            .when(has_block_start, |this| {
                this.child(
                    block()
                        .pt_2()
                        .when(divided, |this| this.pb_2().border_b_1().border_color(border))
                        .children(self.block_start),
                )
            })
            .child(row)
            .when(has_block_end, |this| {
                this.child(
                    block()
                        .pb_2()
                        .when(divided, |this| this.pt_2().border_t_1().border_color(border))
                        .children(self.block_end),
                )
            })
            // The border color and focus ring ease in and out, like a lone `TextInput`.
            .with_spring(
                spring_id,
                SpringAnimation::new(FOCUS_SPRING).to(focused && !disabled),
                move |this, phase| {
                    let focus = phase.interpolate_clamped(0.0, 1.0);
                    let border = phase.interpolate_clamped(idle_border, focus_border);
                    let amount = if invalid { 1.0 } else { focus };
                    this.border_color(border)
                        .when(amount > 0.01, |this| this.child(focus_ring(radius, ring.opacity(amount))))
                },
            )
    }
}
