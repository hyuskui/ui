use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{
    div, prelude::*, px, AnimationExt, AnyElement, App, ClickEvent, ElementId, Entity,
    FontWeight, Hsla, Interpolate, SharedString, SpringAnimation, SpringAnimationElement,
    SpringConfig, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::button::{ButtonSize, ButtonVariant};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One segment of a [`ButtonGroup`].
pub struct GroupButton {
    label: SharedString,
    disabled: bool,
    icon_only: bool,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl GroupButton {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            icon_only: false,
            leading: None,
            trailing: None,
            on_click: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// An element before the label, usually an icon. SVG icons don't inherit the text color,
    /// so give them the color of the group's text.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// An element after the label, such as a chevron on a menu trigger.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Makes the segment a square as wide as the group is tall, for a lone icon. Pass an empty
    /// label and the icon through `leading`.
    pub fn icon_only(mut self) -> Self {
        self.icon_only = true;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// Related actions joined into one control: inner corners are square and neighbours share
/// a border. Segments are drawn here rather than as `Button`s because a `Button` always
/// rounds all four corners, but they use the same variants, sizes and colors.
#[derive(IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    variant: ButtonVariant,
    size: ButtonSize,
    vertical: bool,
    buttons: Vec<GroupButton>,
}

impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::Outline,
            size: ButtonSize::default(),
            vertical: false,
            buttons: Vec::new(),
        }
    }

    /// Defaults to `Outline`, the usual look for a toolbar of related actions.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Stacks the segments top to bottom instead of left to right. Segments stretch to the
    /// widest one.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    pub fn child(mut self, button: GroupButton) -> Self {
        self.buttons.push(button);
        self
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let radius = theme.radius;
        let outline = self.variant == ButtonVariant::Outline;
        let vertical = self.vertical;
        let clear = gpui::transparent_black();

        // Same palette as `Button`, so a group sits naturally next to standalone buttons.
        let (bg, fg, hover_bg, hover_fg) = match self.variant {
            ButtonVariant::Default => (
                theme.primary,
                theme.primary_foreground,
                theme.primary.opacity(0.9),
                theme.primary_foreground,
            ),
            ButtonVariant::Secondary => (
                theme.secondary,
                theme.secondary_foreground,
                theme.secondary.opacity(0.8),
                theme.secondary_foreground,
            ),
            ButtonVariant::Outline => {
                (theme.background, theme.foreground, theme.accent, theme.accent_foreground)
            }
            ButtonVariant::Ghost => {
                (clear, theme.foreground, theme.accent, theme.accent_foreground)
            }
            ButtonVariant::Destructive => (
                theme.destructive,
                theme.destructive_foreground,
                theme.destructive.opacity(0.9),
                theme.destructive_foreground,
            ),
            // A link has no surface to join, so it reads like a row of ghost buttons in the
            // primary color.
            ButtonVariant::Link => (clear, theme.primary, theme.accent, theme.primary),
        };
        let (height, pad_x) = match self.size {
            ButtonSize::Xs => (px(24.0), px(8.0)),
            ButtonSize::Compact => (px(28.0), px(12.0)),
            ButtonSize::Sm => (px(32.0), px(12.0)),
            ButtonSize::Md => (px(36.0), px(16.0)),
            ButtonSize::Lg => (px(40.0), px(24.0)),
        };

        let last = self.buttons.len().saturating_sub(1);
        let mut children: Vec<AnyElement> = Vec::new();
        for (ix, button) in self.buttons.into_iter().enumerate() {
            // Filled variants have no border to share, so a hairline marks the seam instead.
            if ix > 0 && !outline {
                let seam = div().flex_none().bg(theme.input);
                let seam = if vertical { seam.h(px(1.0)).w_full() } else { seam.w(px(1.0)).h(height) };
                children.push(seam.into_any_element());
            }
            let disabled = button.disabled;
            let (first, end) = (ix == 0, ix == last);
            let key =
                ElementId::NamedChild(Arc::new(self.id.clone()), format!("segment-{ix}").into());
            let ease = ease_state(key.clone(), window, cx);
            let hovered = ease.read(cx).hovered && !disabled;
            let target = Paint {
                bg: if hovered { hover_bg } else { bg },
                fg: if hovered { hover_fg } else { fg },
                border: if outline { theme.input } else { clear },
            };
            let segment = div()
                .id(ix)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap_2()
                .h(height)
                .map(|this| if button.icon_only { this.w(height) } else { this.px(pad_x) })
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .map(|this| {
                    if vertical {
                        this.when(first, |this| this.rounded_t(radius))
                            .when(end, |this| this.rounded_b(radius))
                    } else {
                        this.when(first, |this| this.rounded_l(radius))
                            .when(end, |this| this.rounded_r(radius))
                    }
                })
                // Only the first segment draws the leading edge, so neighbours share one
                // 1px border.
                .when(outline, |this| {
                    if vertical {
                        this.border_x_1().border_b_1().when(first, |this| this.border_t_1())
                    } else {
                        this.border_y_1().border_r_1().when(first, |this| this.border_l_1())
                    }
                })
                // Tracks hover even while disabled, so the flag is right once enabled.
                .on_hover(track_hover(&ease))
                .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
                .when(!disabled, |this| {
                    this.cursor_pointer()
                        // Sinks 1px while pressed, like a standalone Button.
                        .relative()
                        .active(|style| style.top(px(1.0)))
                })
                .when_some(button.on_click.filter(|_| !disabled), |this, handler| {
                    this.on_click(move |event, window, cx| handler(event, window, cx))
                })
                .children(button.leading)
                .when(!button.label.is_empty(), |this| this.child(button.label))
                .children(button.trailing);
            // The hover background eases in and out, like shadcn's `transition-all`.
            children.push(
                ease_to(segment, key, &ease, target, cx, |this, paint| {
                    this.bg(paint.bg).text_color(paint.fg).border_color(paint.border)
                })
                .into_any_element(),
            );
        }

        div()
            .id(self.id)
            .flex()
            .map(|this| if vertical { this.flex_col().items_stretch() } else { this.items_center() })
            .rounded(radius)
            .when(outline, |this| this.shadow_xs())
            .children(children)
    }
}

/// shadcn's `transition-colors` (150ms) as a critically damped spring: quick, no overshoot.
const EASE: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);

/// The colors a control eases between as it is hovered or changes state.
#[derive(Clone, Copy, PartialEq)]
struct Paint {
    bg: Hsla,
    fg: Hsla,
    border: Hsla,
}

impl Paint {
    fn mix(self, to: Self, t: f32) -> Self {
        Self {
            bg: mix(self.bg, to.bg, t),
            fg: mix(self.fg, to.fg, t),
            border: mix(self.border, to.border, t),
        }
    }
}

/// Blends like CSS: a transparent end only fades the other color in or out, rather than
/// passing through a dark gray.
fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let from = if from.a == 0.0 { to.opacity(0.0) } else { from };
    let to = if to.a == 0.0 { from.opacity(0.0) } else { to };
    Hsla::interpolate(from, to, t)
}

/// One control's hover flag and color transition, kept across frames.
#[derive(Default)]
struct Ease {
    hovered: bool,
    /// The colors eased from and to; `None` before the first render.
    from_to: Option<(Paint, Paint)>,
    /// Every new target moves the spring on by one, so an interrupted transition keeps its
    /// velocity; `start` is where the current one began.
    start: f32,
    run: f32,
    /// What the spring painted last and at which position, where the next transition starts.
    shown: Rc<Cell<Option<(Paint, f32)>>>,
}

fn ease_state(key: ElementId, window: &mut Window, cx: &mut App) -> Entity<Ease> {
    window.use_keyed_state(key, cx, |_, _| Ease::default())
}

/// An `on_hover` listener that records hover in `ease`, re-rendering only on a change.
fn track_hover(ease: &Entity<Ease>) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    let ease = ease.clone();
    move |hovered, _, cx| {
        ease.update(cx, |ease, cx| {
            if ease.hovered != *hovered {
                ease.hovered = *hovered;
                cx.notify();
            }
        })
    }
}

/// Paints `element` with colors easing toward `target` from whatever was showing, like a CSS
/// color transition. A newly mounted element starts at `target`, so nothing fades in on load.
fn ease_to<E: IntoElement + 'static>(
    element: E,
    id: ElementId,
    ease: &Entity<Ease>,
    target: Paint,
    cx: &mut App,
    paint: impl FnOnce(E, Paint) -> E + 'static,
) -> SpringAnimationElement<E> {
    let (from, start, run, shown) = ease.update(cx, |ease, _| {
        match ease.from_to {
            Some((_, to)) if to == target => {}
            Some((_, to)) => {
                let (shown, position) = ease.shown.get().unwrap_or((to, ease.run));
                ease.from_to = Some((shown, target));
                ease.start = position;
                ease.run += 1.0;
            }
            None => ease.from_to = Some((target, target)),
        }
        let from = ease.from_to.map_or(target, |(from, _)| from);
        (from, ease.start, ease.run, ease.shown.clone())
    });
    element.with_spring(id, SpringAnimation::new(EASE).to(run), move |element, position| {
        let span = run - start;
        let t = if span > 0.0 { ((position - start) / span).clamp(0.0, 1.0) } else { 1.0 };
        let now = from.mix(target, t);
        shown.set(Some((now, position)));
        paint(element, now)
    })
}
