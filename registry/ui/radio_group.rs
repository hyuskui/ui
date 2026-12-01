use std::{rc::Rc, sync::Arc};

use gpui::{
    div, point, prelude::*, px, AnimationExt, AnyElement, App, BoxShadow, ElementId, FocusHandle, FontWeight,
    Hsla, Interpolate, KeyDownEvent, SharedString, SpringAnimation, SpringConfig, Window,
};

use crate::theme::{focus_visible, ActiveTheme, FocusRing};

/// shadcn's 150ms `transition-[color,box-shadow]` as a critically damped spring.
const EASE: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

struct RadioOption {
    label: SharedString,
    description: Option<SharedString>,
    disabled: bool,
    /// Drawn after the label on its line, such as a badge.
    suffix: Option<AnyElement>,
}

/// A set of mutually exclusive options. The parent view owns `selected` (an option index,
/// or `None` before the first pick) and updates it in `on_change`.
///
/// Like a native radio group, the group is one tab stop: focus shows on the checked option
/// (or the first), the arrow keys move to the next option and select it, and Space selects
/// the focused option when none is checked yet.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    selected: Option<usize>,
    options: Vec<RadioOption>,
    horizontal: bool,
    disabled: bool,
    invalid: bool,
    cards: bool,
    rhea: bool,
    label_weight: FontWeight,
    plain_labels: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<ChangeHandler>,
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>, selected: Option<usize>) -> Self {
        Self {
            id: id.into(),
            selected,
            options: Vec::new(),
            horizontal: false,
            disabled: false,
            invalid: false,
            cards: false,
            rhea: false,
            label_weight: FontWeight::MEDIUM,
            plain_labels: false,
            focus_handle: None,
            on_change: None,
        }
    }

    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(RadioOption {
            label: label.into(),
            description: None,
            disabled: false,
            suffix: None,
        });
        self
    }

    pub fn disabled_option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(RadioOption {
            label: label.into(),
            description: None,
            disabled: true,
            suffix: None,
        });
        self
    }

    /// An option with muted helper text under its label.
    pub fn option_with_description(
        mut self,
        label: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        self.options.push(RadioOption {
            label: label.into(),
            description: Some(description.into()),
            disabled: false,
            suffix: None,
        });
        self
    }

    /// rhea, the style of shadcn's drawers and AI elements: choice cards with 16px padding and
    /// `rounded-2xl` corners, a checked card filled `input/30`, and unchecked circles filled
    /// `input/90` with no border.
    pub fn rhea(mut self, rhea: bool) -> Self {
        self.rhea = rhea;
        self
    }

    /// Content after the label of the option added last, on the same line 8px after it, such
    /// as a "Fastest" `Badge` on a choice card.
    pub fn suffix(mut self, element: impl IntoElement) -> Self {
        if let Some(option) = self.options.last_mut() {
            option.suffix = Some(element.into_any_element());
        }
        self
    }

    /// Lay the options out in a row instead of a column.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws destructive circles and labels, like `aria-invalid` in shadcn/ui.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Draws each option as a bordered, full-width card with the circle at the end, like
    /// shadcn/ui's choice cards. The selected card gets a primary border and a tinted fill.
    pub fn cards(mut self, cards: bool) -> Self {
        self.cards = cards;
        self
    }

    /// Focus the group through this handle, such as `form.focus_handle(..)` or one from
    /// `cx.focus_handle()`, to move focus to it from code. Without one it keeps its own.
    /// The labels' weight: medium by default, like shadcn's `FieldLabel`. Its fieldset,
    /// disabled and invalid examples use `FontWeight::NORMAL` (`font-normal`).
    pub fn label_weight(mut self, weight: FontWeight) -> Self {
        self.label_weight = weight;
        self
    }

    /// Plain `Label`s on a 14px line, 12px from the circle, as in shadcn's first radio group
    /// example. By default each option is a `Field` row: a 19.25px label line, 8px from the
    /// circle.
    pub fn plain_labels(mut self, plain: bool) -> Self {
        self.plain_labels = plain;
        self
    }

    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let group_disabled = self.disabled;
        let invalid = self.invalid;
        let cards = self.cards;
        let rhea = self.rhea;
        let group_id = Arc::new(self.id.clone());

        // Options the keyboard can land on, in order.
        let enabled: Vec<usize> = self
            .options
            .iter()
            .enumerate()
            .filter(|(_, option)| !group_disabled && !option.disabled)
            .map(|(ix, _)| ix)
            .collect();
        // A RenderOnce group is rebuilt every frame, but focus has to stay on the same handle,
        // so the group keeps its own under its id unless the caller passes one.
        let focus = self
            .focus_handle
            .unwrap_or_else(|| {
                let key = ElementId::NamedChild(group_id.clone(), "focus".into());
                window.use_keyed_state(key, cx, |_, cx| cx.focus_handle()).read(cx).clone()
            })
            .tab_stop(!enabled.is_empty());
        // Like CSS `:focus-visible`: the ring shows for keyboard use and after the form moves focus
        // here, not after a click.
        let focus_visible = focus_visible(&focus, window, cx);
        let focused_option = self
            .selected
            .filter(|ix| enabled.contains(ix))
            .or_else(|| enabled.first().copied());

        let mut options = Vec::with_capacity(self.options.len());
        for (ix, option) in self.options.into_iter().enumerate() {
            let checked = self.selected == Some(ix);
            let ringed = focus_visible && focused_option == Some(ix);
            let disabled = group_disabled || option.disabled;
            let handler = self.on_change.clone().filter(|_| !disabled && !checked);
            let has_description = option.description.is_some();

            // Hovering anywhere on the option (label included) darkens the circle's border.
            // shadcn's nova radio: an input-colored ring that fills with primary when checked,
            // around a primary-foreground dot. Invalid options get a destructive border until
            // checked, and a destructive ring either way.
            let dark = theme.background.l < 0.5;
            let (idle_border, checked_border) = if ringed {
                (theme.ring, theme.ring)
            } else if invalid {
                (theme.destructive, theme.primary)
            } else if rhea {
                (gpui::transparent_black(), gpui::transparent_black())
            } else {
                (theme.input, theme.primary)
            };
            let ring = if invalid {
                Some(theme.destructive.opacity(if dark { 0.4 } else { 0.2 }))
            } else {
                ringed.then(|| theme.ring.opacity(0.5))
            };
            // `dark:bg-input/30` when unchecked. GPUI paints a shadow under the whole shape, so a
            // ringed control gets an opaque fill to keep the ring outside it, as in CSS.
            let base = match (ring.is_some(), dark) {
                (true, true) => theme.background.blend(theme.input.opacity(0.3)),
                (true, false) => theme.background,
                (false, true) => theme.input.opacity(0.3),
                (false, false) => theme.input.opacity(0.0),
            };
            let base = if rhea && ring.is_none() { theme.input.opacity(theme.input.a * 0.9) } else { base };
            let (fill, dot) = (theme.primary, theme.primary_foreground);

            let circle = div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(16.0))
                .rounded_full()
                .border_1()
                .when_some(ring, |this, color| {
                    this.shadow(vec![BoxShadow {
                        color,
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(3.),
                        inset: false,
                    }])
                })
                // Like shadcn's `mt-px` next to a label and description, or a card's title.
                .when(has_description || cards, |this| this.mt(px(1.0)))
                .when(checked, |this| this.child(div().size(px(8.0)).rounded_full().bg(dot)))
                .with_spring("checked", SpringAnimation::new(EASE).to(checked), move |this, phase| {
                    let t = phase.interpolate_clamped(0.0, 1.0);
                    this.border_color(Hsla::interpolate(idle_border, checked_border, t))
                        .bg(mix(base, fill, t))
                });

            let plain = self.plain_labels && !has_description && !cards;
            let text = div()
                .flex()
                .flex_col()
                .gap(if rhea { px(4.0) } else { px(2.0) })
                .when(cards, |this| this.flex_1())
                .when(disabled && !cards, |this| this.opacity(0.5))
                .child(
                    div()
                        .font_weight(self.label_weight)
                        .line_height(if plain {
                            px(14.0)
                        } else if cards {
                            px(20.0)
                        } else {
                            px(19.25)
                        })
                        .when(invalid, |this| this.text_color(theme.destructive))
                        .when(option.suffix.is_some(), |this| this.flex().items_center().gap_2())
                        .child(option.label)
                        .children(option.suffix),
                )
                .when_some(option.description, |this, description| {
                    this.child(
                        div()
                            .line_height(px(21.0))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(theme.muted_foreground)
                            .child(description),
                    )
                });

            let row = div()
                .id(ix)
                .flex()
                .when(has_description || cards, |this| this.items_start())
                .when(!has_description && !cards, |this| this.items_center())
                .gap(if plain || (rhea && cards) { px(12.0) } else { px(8.0) })
                .text_sm()
                .text_color(theme.foreground)
                .when(disabled, |this| this.cursor_not_allowed())
                .when(!disabled, |this| this.cursor_pointer())
                .map(|this| {
                    if cards {
                        this.w_full()
                            .p(if rhea { px(16.0) } else { px(10.0) })
                            .rounded(if rhea { theme.radius_2xl() } else { theme.radius_lg() })
                            .border_1()
                            .when(disabled, |this| this.opacity(0.5))
                            .child(text)
                            .child(circle)
                    } else {
                        this.child(circle).child(text)
                    }
                })
                .when_some(handler, |this, handler| {
                    this.on_click(move |_, window, cx| handler(&ix, window, cx))
                });

            let (border, primary, input) = (theme.border, theme.primary, theme.input);
            options.push(row.with_spring(
                ("card", ix),
                SpringAnimation::new(EASE).to(checked),
                move |this, phase| {
                    if !cards {
                        return this;
                    }
                    let t = phase.interpolate_clamped(0.0, 1.0);
                    // rhea's checked card keeps its border and fills `input/30`.
                    if rhea {
                        return this.border_color(border).bg(input.opacity(input.a * 0.3 * t));
                    }
                    // A checked card: `border-primary/30 bg-primary/5`.
                    this.border_color(Hsla::interpolate(border, primary.opacity(0.3), t))
                        .bg(primary.opacity(0.05 * t))
                },
            ));
        }

        let selected = self.selected;
        let keys = self.on_change.clone().filter(|_| !enabled.is_empty()).map(|handler| {
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let position = focused_option.and_then(|ix| enabled.iter().position(|&e| e == ix));
                let next = match (event.keystroke.key.as_str(), position) {
                    ("down" | "right", Some(pos)) => enabled[(pos + 1) % enabled.len()],
                    ("up" | "left", Some(pos)) => enabled[pos.checked_sub(1).unwrap_or(enabled.len() - 1)],
                    ("space", Some(pos)) => enabled[pos],
                    _ => return,
                };
                cx.stop_propagation();
                if selected != Some(next) {
                    handler(&next, window, cx);
                }
            }
        });

        div()
            .id(self.id)
            .when(focused_option.is_some(), |this| this.track_focus(&focus).end_visible_focus_on_press(&focus, cx))
            .when_some(keys, |this, keys| this.on_key_down(keys))
            .flex()
            .when(self.horizontal, |this| this.flex_row().gap_6())
            // shadcn's `grid gap-2`.
            .when(!self.horizontal, |this| this.flex_col().gap_2())
            .children(options)
    }
}

/// Blends like CSS: a transparent end only fades the other color in or out.
fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let from = if from.a == 0.0 { to.opacity(0.0) } else { from };
    Hsla::interpolate(from, to, t)
}
