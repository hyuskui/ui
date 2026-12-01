use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui::{
    div, point, prelude::*, px, AnimationExt, AnyElement, App, BoxShadow, ClickEvent, ElementId,
    Entity, Focusable, FontWeight, Hsla, Interpolate, MouseButton, SharedString,
    SpringAnimation, SpringAnimationElement, SpringConfig, Window,
};

use crate::theme::{ActiveTheme, Theme};
use crate::ui::button::{ButtonSize, ButtonVariant};
use crate::ui::input::TextInput;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type Wrap = Box<dyn FnOnce(AnyElement) -> AnyElement>;

/// One button of a [`ButtonGroup`].
pub struct GroupButton {
    label: SharedString,
    variant: Option<ButtonVariant>,
    disabled: bool,
    icon_only: bool,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    on_click: Option<ClickHandler>,
    wrap: Option<Wrap>,
}

impl GroupButton {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: None,
            disabled: false,
            icon_only: false,
            leading: None,
            trailing: None,
            on_click: None,
            wrap: None,
        }
    }

    /// Overrides the group's variant for this button.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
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

    /// An element after the label, such as a chevron on a menu trigger. A lone trailing icon
    /// with no label sits 2px nearer the button before it, like shadcn's split menu trigger.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Makes the button a square as wide as the group is tall, for a lone icon. Pass an empty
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

    /// Wraps the drawn button, e.g. to make it the trigger of a `DropdownMenu`, `Popover` or
    /// `Tooltip`: `.wrap(move |button| DropdownMenu::new(..).trigger(button).into_any_element())`.
    pub fn wrap(mut self, wrap: impl FnOnce(AnyElement) -> AnyElement + 'static) -> Self {
        self.wrap = Some(Box::new(wrap));
        self
    }
}

enum Segment {
    Button(GroupButton),
    Input(Entity<TextInput>),
    Text(AnyElement),
    Separator,
    Group(ButtonGroup),
    Element(AnyElement),
}

/// Related controls joined into one: inner corners are square and neighbours share a border,
/// like shadcn's `ButtonGroup`. It holds buttons, inputs, text and separators; groups put
/// inside a group sit side by side with a gap instead.
#[derive(IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    variant: ButtonVariant,
    size: ButtonSize,
    vertical: bool,
    rounded_full: bool,
    segments: Vec<Segment>,
}

impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::Outline,
            size: ButtonSize::default(),
            vertical: false,
            rounded_full: false,
            segments: Vec::new(),
        }
    }

    /// The buttons' variant. Defaults to `Outline`, the usual look for a toolbar of related
    /// actions.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The height and padding of every button, input and text, from `ButtonSize::Xs` to `Lg`.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Stacks the controls top to bottom instead of left to right. They stretch to the widest
    /// one.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Fully rounded ends, for a pill-shaped group.
    pub fn rounded_full(mut self) -> Self {
        self.rounded_full = true;
        self
    }

    pub fn child(mut self, button: GroupButton) -> Self {
        self.segments.push(Segment::Button(button));
        self
    }

    /// A text field joined to the buttons. Create it with `.bare()`; the group draws its
    /// border, padding and focus ring.
    pub fn input(mut self, input: Entity<TextInput>) -> Self {
        self.segments.push(Segment::Input(input));
        self
    }

    /// A label on a muted surface, like shadcn's `ButtonGroupText`.
    pub fn text(mut self, text: impl IntoElement) -> Self {
        self.segments.push(Segment::Text(text.into_any_element()));
        self
    }

    /// A hairline between two buttons, like shadcn's `ButtonGroupSeparator`. Use it between
    /// filled buttons, which have no border to share.
    pub fn separator(mut self) -> Self {
        self.segments.push(Segment::Separator);
        self
    }

    /// Any element, drawn as is. Use it for a control with its own border and corners, such
    /// as an `InputGroup`, alone in a group inside a group of groups.
    pub fn element(mut self, element: impl IntoElement) -> Self {
        self.segments.push(Segment::Element(element.into_any_element()));
        self
    }

    /// A group inside this one. A group of groups lays them out side by side, 8px apart.
    pub fn group(mut self, group: ButtonGroup) -> Self {
        self.segments.push(Segment::Group(group));
        self
    }
}

/// The colors of a `Button` variant: idle background and text, hovered background and text,
/// and the border.
fn palette(variant: ButtonVariant, theme: &Theme) -> (Hsla, Hsla, Hsla, Hsla, Hsla) {
    let clear = gpui::transparent_black();
    let dark = theme.background.l < 0.5;
    match variant {
        ButtonVariant::Default => {
            (theme.primary, theme.primary_foreground, theme.primary.opacity(0.8), theme.primary_foreground, clear)
        }
        ButtonVariant::Secondary => (
            theme.secondary,
            theme.secondary_foreground,
            theme.secondary.blend(theme.foreground.opacity(0.05)),
            theme.secondary_foreground,
            clear,
        ),
        ButtonVariant::Outline if dark => (
            theme.input.opacity(theme.input.a * 0.3),
            theme.foreground,
            theme.input.opacity(theme.input.a * 0.5),
            theme.foreground,
            theme.input,
        ),
        ButtonVariant::Outline => (theme.background, theme.foreground, theme.muted, theme.foreground, theme.border),
        ButtonVariant::Ghost => (
            clear,
            theme.foreground,
            if dark { theme.muted.opacity(0.5) } else { theme.muted },
            theme.foreground,
            clear,
        ),
        ButtonVariant::Destructive => (
            theme.destructive.opacity(if dark { 0.2 } else { 0.1 }),
            theme.destructive,
            theme.destructive.opacity(if dark { 0.3 } else { 0.2 }),
            theme.destructive,
            clear,
        ),
        // A link has no surface to join, so it reads like a row of ghost buttons in the
        // primary color.
        ButtonVariant::Link => (clear, theme.primary, theme.muted, theme.primary, clear),
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let vertical = self.vertical;

        // A group of groups: shadcn's `has-[>[data-slot=button-group]]:gap-2`.
        if self.segments.iter().any(|segment| matches!(segment, Segment::Group(_))) {
            return div()
                .id(self.id)
                .flex()
                .when(vertical, |this| this.flex_col())
                .items_center()
                .gap_2()
                .children(self.segments.into_iter().map(|segment| match segment {
                    Segment::Group(group) => {
                        let group = if self.rounded_full { group.rounded_full() } else { group };
                        group.into_any_element()
                    }
                    other => ButtonGroup {
                        id: ElementId::Name("inner".into()),
                        variant: self.variant,
                        size: self.size,
                        vertical,
                        rounded_full: self.rounded_full,
                        segments: vec![other],
                    }
                    .into_any_element(),
                }))
                .into_any_element();
        }

        // Inside a group every size keeps the `rounded-lg` corners.
        let radius = if self.rounded_full { px(9999.0) } else { theme.radius_lg() };
        let (height, pad_x) = match self.size {
            ButtonSize::Xs => (px(24.0), px(8.0)),
            ButtonSize::Compact => (px(28.0), px(12.0)),
            ButtonSize::Sm => (px(28.0), px(10.0)),
            ButtonSize::Md => (px(32.0), px(10.0)),
            ButtonSize::Lg => (px(36.0), px(10.0)),
        };
        let text_size = match self.size {
            ButtonSize::Xs => px(12.0),
            ButtonSize::Sm => px(12.8),
            _ => px(14.0),
        };

        let joined: Vec<usize> = self
            .segments
            .iter()
            .enumerate()
            .filter(|(_, segment)| !matches!(segment, Segment::Separator | Segment::Element(_)))
            .map(|(ix, _)| ix)
            .collect();
        let (first_ix, last_ix) = (joined.first().copied(), joined.last().copied());

        let mut children: Vec<AnyElement> = Vec::new();
        for (ix, segment) in self.segments.into_iter().enumerate() {
            let first = Some(ix) == first_ix;
            let last = Some(ix) == last_ix;
            // Corners on the group's two ends, and one shared border between neighbours:
            // everything after the first drops its leading edge.
            let shape = move |this: gpui::Stateful<gpui::Div>| {
                let this = if vertical {
                    this.when(first, |this| this.rounded_t(radius)).when(last, |this| this.rounded_b(radius))
                } else {
                    this.when(first, |this| this.rounded_l(radius)).when(last, |this| this.rounded_r(radius))
                };
                if vertical {
                    this.border_x_1().border_b_1().when(first, |this| this.border_t_1())
                } else {
                    this.border_y_1().border_r_1().when(first, |this| this.border_l_1())
                }
            };
            let key = ElementId::NamedChild(Arc::new(self.id.clone()), format!("segment-{ix}").into());
            match segment {
                Segment::Separator => {
                    // `bg-input` with 1px inset at the ends (`my-px`).
                    let line = div().flex_none().bg(theme.input);
                    children.push(
                        if vertical { line.h(px(1.0)).mx(px(1.0)) } else { line.w(px(1.0)).my(px(1.0)) }
                            .into_any_element(),
                    );
                }
                Segment::Group(_) => {}
                Segment::Element(element) => children.push(element),
                Segment::Text(text) => {
                    children.push(
                        shape(div().id(ix))
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap_2()
                            .h(height)
                            .px(px(10.0))
                            .bg(theme.muted)
                            .border_color(theme.border)
                            .text_size(text_size)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.foreground)
                            .child(text)
                            .into_any_element(),
                    );
                }
                Segment::Input(input) => {
                    let focused = input.read(cx).is_focused(window);
                    let focus_handle = input.focus_handle(cx);
                    let dark = theme.background.l < 0.5;
                    children.push(
                        shape(div().id(ix))
                            .relative()
                            .flex()
                            .flex_1()
                            .min_w(px(192.0))
                            .items_center()
                            .h(height)
                            .px(px(10.0))
                            .text_sm()
                            .cursor_text()
                            .when(dark, |this| this.bg(theme.input.opacity(theme.input.a * 0.3)))
                            .border_color(if focused { theme.ring } else { theme.input })
                            // nova's `focus-visible:ring-3 ring-ring/50`, raised over the
                            // neighbouring border.
                            .when(focused, |this| {
                                this.shadow(vec![BoxShadow {
                                    color: theme.ring.opacity(0.5),
                                    offset: point(px(0.), px(0.)),
                                    blur_radius: px(0.),
                                    spread_radius: px(3.),
                                    inset: false,
                                }])
                            })
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| window.focus(&focus_handle, cx))
                            .child(div().flex_1().min_w_0().child(input))
                            .into_any_element(),
                    );
                }
                Segment::Button(button) => {
                    let variant = button.variant.unwrap_or(self.variant);
                    let (bg, fg, hover_bg, hover_fg, border) = palette(variant, &theme);
                    let disabled = button.disabled;
                    let ease = ease_state(key.clone(), window, cx);
                    let hovered = ease.read(cx).hovered && !disabled;
                    let target = Paint {
                        bg: if hovered { hover_bg } else { bg },
                        fg: if hovered { hover_fg } else { fg },
                        border,
                    };
                    let has_label = !button.label.is_empty();
                    // A lone trailing icon, like the chevron of a split menu button, sits 2px
                    // nearer the button before it (shadcn's `pl-2!`).
                    let lone_trailing = !has_label && button.leading.is_none() && button.trailing.is_some();
                    let (pad_left, pad_right) = if button.icon_only {
                        (px(0.0), px(0.0))
                    } else if lone_trailing {
                        (pad_x - px(2.0), pad_x)
                    } else {
                        (pad_x, pad_x)
                    };
                    let segment = shape(div().id(ix))
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .map(|this| match self.size {
                            ButtonSize::Md | ButtonSize::Lg => this.gap_1p5(),
                            _ => this.gap_1(),
                        })
                        .h(height)
                        .map(|this| if button.icon_only { this.w(height) } else { this.pl(pad_left).pr(pad_right) })
                        .text_size(text_size)
                        .font_weight(FontWeight::MEDIUM)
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
                        .when(has_label, |this| this.child(button.label))
                        .children(button.trailing);
                    // The hover background eases in and out, like shadcn's `transition-all`.
                    let segment = ease_to(segment, key, &ease, target, cx, |this, paint| {
                        this.bg(paint.bg).text_color(paint.fg).border_color(paint.border)
                    })
                    .into_any_element();
                    children.push(match button.wrap {
                        Some(wrap) => wrap(segment),
                        None => segment,
                    });
                }
            }
        }

        div()
            .id(self.id)
            .flex()
            .map(|this| if vertical { this.flex_col().items_stretch() } else { this.items_stretch() })
            .children(children)
            .into_any_element()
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
