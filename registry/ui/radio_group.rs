use std::{rc::Rc, sync::Arc};

use gpui::{
    div, point, prelude::*, px, AnimationExt, App, BoxShadow, ElementId, FocusHandle, FontWeight,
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
            focus_handle: None,
            on_change: None,
        }
    }

    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(RadioOption {
            label: label.into(),
            description: None,
            disabled: false,
        });
        self
    }

    pub fn disabled_option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(RadioOption {
            label: label.into(),
            description: None,
            disabled: true,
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
        });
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
            let key = ElementId::NamedChild(group_id.clone(), format!("option-{ix}").into());
            let hover = window.use_keyed_state(key, cx, |_, _| false);
            let hovered = *hover.read(cx) && !disabled && !invalid;
            let (idle_border, hover_border) = if invalid {
                (theme.destructive, theme.destructive)
            } else if ringed {
                (theme.ring, theme.ring)
            } else {
                (theme.input, theme.muted_foreground)
            };
            let dot = if invalid { theme.destructive } else { theme.primary };

            let circle = div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(16.0))
                .rounded_full()
                .border_1()
                .bg(theme.background)
                .map(|this| {
                    let ring = if invalid {
                        Some(theme.destructive.opacity(0.2))
                    } else {
                        ringed.then(|| theme.ring.opacity(0.5))
                    };
                    match ring {
                        Some(color) => this.shadow(vec![BoxShadow {
                            color,
                            offset: point(px(0.), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(3.),
                            inset: false,
                        }]),
                        None => this.shadow_xs(),
                    }
                })
                // Lines the circle up with the label's 20px line when it starts at the top.
                .when(has_description, |this| this.mt(px(2.0)))
                // The dot grows and fades in when picked, and out when another is.
                .child(div().with_spring(
                    "dot",
                    SpringAnimation::new(EASE).to(checked),
                    move |this, phase| {
                        let t = phase.interpolate_clamped(0.0, 1.0);
                        this.when(t > 0.01, |this| {
                            this.size(px(8.0) * (0.5 + 0.5 * t)).rounded_full().bg(dot.opacity(t))
                        })
                    },
                ))
                .with_spring("ring", SpringAnimation::new(EASE).to(hovered), move |this, phase| {
                    this.border_color(phase.interpolate_clamped(idle_border, hover_border))
                });

            let text = div()
                .flex()
                .flex_col()
                .gap_1()
                .line_height(px(20.0))
                .when(cards, |this| this.flex_1())
                .child(
                    div()
                        .when(invalid, |this| this.text_color(theme.destructive))
                        .child(option.label),
                )
                .when_some(option.description, |this, description| {
                    this.child(
                        div()
                            .font_weight(FontWeight::NORMAL)
                            .text_color(theme.muted_foreground)
                            .child(description),
                    )
                });

            let row = div()
                .id(ix)
                .flex()
                .when(has_description, |this| this.items_start())
                .when(!has_description, |this| this.items_center())
                .gap_3()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.foreground)
                .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                .when(!disabled, |this| this.cursor_pointer())
                .on_hover(move |hovered, _, cx| {
                    hover.update(cx, |hover, cx| {
                        if *hover != *hovered {
                            *hover = *hovered;
                            cx.notify();
                        }
                    })
                })
                .map(|this| {
                    if cards {
                        this.w_full()
                            .p_4()
                            .rounded(theme.radius)
                            .border_1()
                            .child(text)
                            .child(circle)
                    } else {
                        this.child(circle).child(text)
                    }
                })
                .when_some(handler, |this, handler| {
                    this.on_click(move |_, window, cx| handler(&ix, window, cx))
                });

            // A picked card's border and tint fade in.
            let (border, primary) = (theme.border, theme.primary);
            options.push(row.with_spring(
                ("card", ix),
                SpringAnimation::new(EASE).to(checked),
                move |this, phase| {
                    if !cards {
                        return this;
                    }
                    let t = phase.interpolate_clamped(0.0, 1.0);
                    this.border_color(Hsla::interpolate(border, primary, t))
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
            .when(!self.horizontal, |this| this.flex_col().gap_3())
            .children(options)
    }
}
