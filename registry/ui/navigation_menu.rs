use std::{f32::consts::PI, rc::Rc, time::Duration};

use gpui::{
    anchored, deferred, div, point, prelude::*, px, radians, svg, AnchoredPositionMode, AnyElement, App,
    Bounds, ClickEvent, ElementId, Entity, FocusHandle, FontWeight, Pixels, SharedString, Task,
    Transformation, Window,
};

use crate::icons::CHEVRON_DOWN;
use crate::theme::ActiveTheme;
use crate::ui::dropdown_menu::HostWait;
use crate::ui::popover::{
    animation_clock, box_shadow, cubic_bezier, fade_shadow, focus_when_mounted, Presence, Transition,
};

/// Base UI's defaults: a resting pointer opens a panel almost at once, and leaving the menu
/// closes it almost at once too.
const OPEN_DELAY: Duration = Duration::from_millis(50);
const CLOSE_DELAY: Duration = Duration::from_millis(50);
/// shadcn's `sideOffset={8}` between the trigger row and the panel.
const SIDE_OFFSET: Pixels = px(8.0);
/// The panel's `p-1` around each item's content.
const PANEL_PADDING: Pixels = px(4.0);
/// How long the panel takes to grow, shrink and slide to another item, and its contents to
/// cross-fade: base-nova's `duration-[0.35s]`.
const MORPH: Duration = Duration::from_millis(350);

/// base-nova's `ease-[cubic-bezier(0.22,1,0.36,1)]`, a fast start that settles slowly.
fn ease_out_quint(t: f32) -> f32 {
    cubic_bezier(0.22, 1.0, 0.36, 1.0, t)
}

/// Tailwind's default `transition` curve, which the chevron turns on.
fn ease_in_out(t: f32) -> f32 {
    cubic_bezier(0.4, 0.0, 0.2, 1.0, t)
}

/// The panel opens over 350ms; it closes over 150ms (`data-ending-style:duration-150`).
const PANEL_TRANSITION: Transition = Transition {
    enter: MORPH,
    exit: Duration::from_millis(150),
    easing: ease_out_quint,
};
/// Contents trade places inside the panel by fading over the same 350ms.
const CONTENT_TRANSITION: Transition = Transition {
    enter: MORPH,
    exit: MORPH,
    easing: ease_out_quint,
};
/// The trigger's chevron turns over 300ms (`transition duration-300`).
const CHEVRON_TRANSITION: Transition = Transition {
    enter: Duration::from_millis(300),
    exit: Duration::from_millis(300),
    easing: ease_in_out,
};

type OpenChangeHandler = Rc<dyn Fn(&Option<usize>, &mut Window, &mut App) + 'static>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A top-level entry: either a trigger that opens a content panel, or a plain link.
pub struct NavigationMenuItem {
    label: SharedString,
    content: Option<AnyElement>,
    width: Pixels,
    on_click: Option<ClickHandler>,
}

impl NavigationMenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            content: None,
            width: px(384.0),
            on_click: None,
        }
    }

    /// The panel shown below the trigger. Without content the item is a plain link.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Width of the content, like the `w-96` on shadcn's list; the panel adds 4px around it.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// Runs when a link item is clicked. Items with content toggle their panel instead.
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// A row of site navigation links whose triggers open content panels on hover or click.
/// The parent view owns which panel is open.
///
/// Like shadcn's (Base UI's), all items share one panel: moving between triggers slides and
/// resizes it to the next item while the contents cross-fade.
#[derive(IntoElement)]
pub struct NavigationMenu {
    id: ElementId,
    open: Option<usize>,
    items: Vec<NavigationMenuItem>,
    on_open_change: Option<OpenChangeHandler>,
}

/// The panel's left edge and size, the values it morphs between.
#[derive(Clone, Copy, Default, PartialEq)]
struct Geometry {
    left: f32,
    width: f32,
    height: f32,
}

impl Geometry {
    fn lerp(self, to: Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            left: mix(self.left, to.left),
            width: mix(self.width, to.width),
            height: mix(self.height, to.height),
        }
    }
}

/// Kept across frames: trigger bounds are only known after layout and the panel sits under
/// them; content heights are only known once laid out and the panel morphs to them; the
/// hover-intent timer has to be cancellable when the pointer comes back; the focus handle has
/// to outlive a frame for Escape to reach the panel.
struct NavigationMenuState {
    trigger_bounds: Vec<Bounds<Pixels>>,
    focus: FocusHandle,
    pending: Option<Task<()>>,
    was_open: Option<usize>,
    /// The latest open value, including one asked for earlier in the same event.
    open: Option<usize>,
    /// Which items have a panel; the others are plain links.
    has_content: Vec<bool>,
    /// GPUI reports leaving one trigger and entering the next in either order, so hover is
    /// recorded first and acted on from the combined state.
    hovered_trigger: Option<usize>,
    /// The panel, and the strip bridging the gap above it, each report hover on their own.
    panel_hovered: bool,
    bridge_hovered: bool,
    /// The panel fading and zooming in and out as a whole.
    panel: Presence,
    /// Lets a docs host grow the frame before the panel is placed, as the menus do.
    host: HostWait,
    /// Whether the panel counts as an overlay this frame.
    marked: bool,
    /// One per item, so the content being left fades out while the next fades in.
    contents: Vec<Presence>,
    /// One per item, for the chevron's turn.
    chevrons: Vec<Presence>,
    /// Each content's laid-out height, including the panel's padding.
    heights: Vec<Option<Pixels>>,
    /// The item the panel shows or last showed, so it keeps its place while closing.
    shown: Option<usize>,
    /// The morph in flight: where it started, where it is going, and when it started.
    from: Geometry,
    to: Geometry,
    since: Duration,
    /// Whether `to` has the content's real height; until then the panel can't morph from it.
    to_measured: bool,
}

impl NavigationMenuState {
    fn content_hovered(&self) -> bool {
        self.panel_hovered || self.bridge_hovered
    }

    fn geometry(&self, now: Duration) -> Geometry {
        let t = now.saturating_sub(self.since).as_secs_f32() / MORPH.as_secs_f32();
        // Land exactly on `to`: a lerp at t = 1 can miss by a bit in f32, and the caller keeps
        // requesting frames until the geometry equals `to`.
        if t >= 1.0 {
            return self.to;
        }
        self.from.lerp(self.to, ease_out_quint(t))
    }
}

/// Decides what the pointer's position means for the open panel.
fn sync(state: &Entity<NavigationMenuState>, emit: &OpenChangeHandler, window: &mut Window, cx: &mut App) {
    let (open, hovered, content_hovered, has_content) = {
        let state = state.read(cx);
        let has_content = state.hovered_trigger.is_some_and(|ix| state.has_content.get(ix) == Some(&true));
        (state.open, state.hovered_trigger, state.content_hovered(), has_content)
    };
    match hovered {
        Some(ix) if has_content && open == Some(ix) => cancel(state, cx),
        // Already browsing: switch panels without waiting.
        Some(ix) if has_content && open.is_some() => request(state, emit, Some(ix), window, cx),
        Some(ix) if has_content => schedule(state, emit, Some(ix), OPEN_DELAY, window, cx),
        _ if content_hovered => cancel(state, cx),
        // On a plain link or off the menu: close after a grace period.
        _ if open.is_some() => schedule(state, emit, None, CLOSE_DELAY, window, cx),
        _ => cancel(state, cx),
    }
}

/// Asks for `next` now, dropping any pending change.
fn request(
    state: &Entity<NavigationMenuState>,
    emit: &OpenChangeHandler,
    next: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |state, _| {
        state.pending = None;
        state.open = next;
    });
    emit(&next, window, cx);
}

/// Asks for `next` after `delay`. Replacing the pending task drops, and so cancels, the last one.
fn schedule(
    state: &Entity<NavigationMenuState>,
    emit: &OpenChangeHandler,
    next: Option<usize>,
    delay: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    let emit = emit.clone();
    let task_state = state.clone();
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(delay).await;
        cx.update(|window, cx| request(&task_state, &emit, next, window, cx)).ok();
    });
    state.update(cx, |state, _| state.pending = Some(task));
}

fn cancel(state: &Entity<NavigationMenuState>, cx: &mut App) {
    state.update(cx, |state, _| state.pending = None);
}

/// Records whether the panel or its bridge is under the pointer, then re-decides.
fn set_hover(
    state: &Entity<NavigationMenuState>,
    emit: &Option<OpenChangeHandler>,
    bridge: bool,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |state, _| {
        if bridge {
            state.bridge_hovered = hovered;
        } else {
            state.panel_hovered = hovered;
        }
    });
    if let Some(emit) = emit {
        sync(state, emit, window, cx);
    }
}

impl NavigationMenu {
    pub fn new(id: impl Into<ElementId>, open: Option<usize>) -> Self {
        Self {
            id: id.into(),
            open,
            items: Vec::new(),
            on_open_change: None,
        }
    }

    pub fn item(mut self, item: NavigationMenuItem) -> Self {
        self.items.push(item);
        self
    }

    /// Receives the index of the panel to open next, or `None` to close.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for NavigationMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| NavigationMenuState {
            trigger_bounds: Vec::new(),
            focus: cx.focus_handle(),
            pending: None,
            was_open: None,
            open: None,
            has_content: Vec::new(),
            hovered_trigger: None,
            panel_hovered: false,
            bridge_hovered: false,
            panel: Presence::default(),
            host: HostWait::default(),
            marked: false,
            contents: Vec::new(),
            chevrons: Vec::new(),
            heights: Vec::new(),
            shown: None,
            from: Geometry::default(),
            to: Geometry::default(),
            since: Duration::ZERO,
            to_measured: false,
        });
        let has_content: Vec<bool> = self.items.iter().map(|item| item.content.is_some()).collect();
        let widths: Vec<Pixels> = self.items.iter().map(|item| item.width).collect();
        let item_count = self.items.len();
        let now = animation_clock(cx);
        let (trigger_bounds, focus, just_opened, panel, contents, chevrons, shown, geometry, measured) =
            state.update(cx, |state, cx| {
                let just_opened = open.is_some() && state.was_open.is_none();
                state.was_open = open;
                state.open = open;
                state.has_content = has_content;
                // A panel that closed under the pointer never reports the pointer leaving it.
                if open.is_none() {
                    state.panel_hovered = false;
                    state.bridge_hovered = false;
                }
                state.contents.resize(item_count, Presence::default());
                state.chevrons.resize(item_count, Presence::default());
                state.heights.resize(item_count, None);

                let waiting = state.host.waiting(open.is_some(), window, cx);
                let panel = state.panel.update(open.is_some() && !waiting, PANEL_TRANSITION, window, cx);
                state.host.set_visible(panel.visible());
                // Counts as an overlay while waiting too, since that is what grows the frame.
                state.marked = !state.trigger_bounds.is_empty() && (panel.visible() || waiting);
                let contents: Vec<_> = state
                    .contents
                    .iter_mut()
                    .enumerate()
                    .map(|(ix, presence)| presence.update(open == Some(ix), CONTENT_TRANSITION, window, cx))
                    .collect();
                let chevrons: Vec<_> = state
                    .chevrons
                    .iter_mut()
                    .enumerate()
                    .map(|(ix, presence)| presence.update(open == Some(ix), CHEVRON_TRANSITION, window, cx).value)
                    .collect();

                if let Some(ix) = open {
                    state.shown = Some(ix);
                }
                // Where the shown item wants the panel: under its trigger, sized to its content.
                let target = state.shown.and_then(|ix| {
                    let trigger = state.trigger_bounds.get(ix)?;
                    Some((
                        Geometry {
                            left: trigger.left().into(),
                            width: f32::from(widths.get(ix).copied()? + PANEL_PADDING * 2.0),
                            height: state.heights.get(ix).copied().flatten().map(f32::from).unwrap_or(0.0),
                        },
                        state.heights.get(ix).copied().flatten().is_some(),
                    ))
                });
                let mut measured = true;
                if let Some((target, known)) = target {
                    measured = known;
                    if target != state.to || known != state.to_measured {
                        // Opening from closed, or a height first learned, jumps; a switch between
                        // open items morphs from wherever the panel is now.
                        let morph = !just_opened && panel.visible() && state.to_measured && known;
                        state.from = if morph { state.geometry(now) } else { target };
                        state.to = target;
                        state.to_measured = known;
                        state.since = now;
                    }
                }
                let geometry = state.geometry(now);
                if geometry != state.to {
                    window.request_animation_frame();
                }
                (
                    state.trigger_bounds.clone(),
                    state.focus.clone(),
                    just_opened,
                    panel,
                    contents,
                    chevrons,
                    state.shown,
                    geometry,
                    measured,
                )
            });
        if state.read(cx).marked {
            crate::theme::mark_overlay(cx);
        }
        if just_opened {
            focus_when_mounted(focus.clone(), window);
        }

        let theme = cx.theme();
        let (muted, fg, panel_bg, panel_fg, radius) =
            (theme.muted, theme.foreground, theme.card, theme.card_foreground, theme.radius_lg());
        // `ring-1 ring-foreground/10` and plain `shadow`.
        let panel_shadow = vec![
            box_shadow(theme.foreground.opacity(0.1), 0.0, 0.0, 1.0),
            box_shadow(gpui::black().opacity(0.1), 1.0, 3.0, 0.0),
            box_shadow(gpui::black().opacity(0.1), 1.0, 2.0, -1.0),
        ];
        let emit = self.on_open_change;

        let mut layers = Vec::new();
        let mut triggers = Vec::with_capacity(self.items.len());
        for (ix, item) in self.items.into_iter().enumerate() {
            let is_open = open == Some(ix);
            let has_content = item.content.is_some();

            // shadcn's `navigationMenuTriggerStyle`: `h-9 px-2.5 py-1.5 rounded-lg`, a muted
            // fill on hover, and half of it while its panel is open.
            let trigger = div()
                .id(("nav-trigger", ix))
                .flex()
                .items_center()
                .h(px(36.0))
                .px(px(10.0))
                .rounded(radius)
                .text_sm()
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .cursor_pointer()
                .when(is_open, |this| this.bg(muted.opacity(0.5)))
                .hover(move |style| style.bg(muted))
                .child(item.label)
                .when(has_content, |this| {
                    // A space then `ml-1`, and `top-px`.
                    this.child(
                        svg()
                            .data(CHEVRON_DOWN)
                            .flex_none()
                            .size(px(12.0))
                            .ml(px(3.0))
                            .mt(px(2.0))
                            .text_color(fg)
                            .with_transformation(Transformation::rotate(radians(PI * chevrons[ix]))),
                    )
                })
                .when_some(emit.clone(), |this, emit| {
                    let state = state.clone();
                    this.on_hover(move |hovered, window, cx| {
                        state.update(cx, |state, _| {
                            if *hovered {
                                state.hovered_trigger = Some(ix);
                            } else if state.hovered_trigger == Some(ix) {
                                state.hovered_trigger = None;
                            }
                        });
                        sync(&state, &emit, window, cx);
                    })
                })
                .map(|this| {
                    let emit = emit.clone();
                    let state = state.clone();
                    let on_click = item.on_click.clone();
                    this.on_click(move |event, window, cx| {
                        cancel(&state, cx);
                        if !has_content {
                            if let Some(on_click) = &on_click {
                                on_click(event, window, cx);
                            }
                        }
                        let next = (has_content && !is_open).then_some(ix);
                        if let Some(emit) = emit.as_ref().filter(|_| next != open) {
                            request(&state, emit, next, window, cx);
                        }
                    })
                });
            triggers.push(trigger);

            let frame = contents[ix];
            // The shown item stays while the panel fades out, even after its own fade ends.
            let keep = panel.visible() && (frame.visible() || shown == Some(ix));
            if let (true, Some(content)) = (keep, item.content) {
                let opacity = if shown == Some(ix) && open.is_none() { 1.0 } else { frame.value };
                let measure_state = state.clone();
                // Laid out at its own size whatever the panel's, so the panel can morph to it.
                layers.push(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .on_children_prepainted(move |bounds, _, cx| {
                            let height = bounds.first().map(|b| b.size.height);
                            measure_state.update(cx, |state, cx| {
                                if state.heights.get(ix).copied().flatten() != height {
                                    if let Some(slot) = state.heights.get_mut(ix) {
                                        *slot = height;
                                    }
                                    cx.notify();
                                }
                            });
                        })
                        .child(
                            div()
                                .w(item.width + PANEL_PADDING * 2.0)
                                .p(PANEL_PADDING)
                                .opacity(opacity)
                                .child(content),
                        ),
                );
            }
        }

        let row = trigger_bounds.first().copied();
        let popup = row.filter(|_| panel.visible() && geometry.width > 0.0).map(|row| {
            // GPUI can't scale, so the `scale-90` the panel zooms from is drawn as its box
            // growing from 90% about the open trigger's middle, contents left unscaled inside.
            let scale = 0.9 + 0.1 * panel.value;
            let origin = shown
                .and_then(|ix| trigger_bounds.get(ix))
                .map(|b| f32::from(b.center().x) - geometry.left)
                .unwrap_or(0.0);
            let left = geometry.left + origin * (1.0 - scale);
            let all_triggers = trigger_bounds.clone();
            let hover_state = state.clone();
            let hover_emit = emit.clone();
            let bridge_state = state.clone();
            let bridge_emit = emit.clone();
            let outside_emit = emit.clone();
            let escape_emit = emit.clone();
            let panel_box = div()
                .id("nav-panel")
                .relative()
                .when(open.is_some(), |this| this.occlude().track_focus(&focus))
                .w(px(geometry.width * scale))
                .when(measured, |this| this.h(px(geometry.height * scale)))
                .overflow_hidden()
                .rounded(radius)
                .bg(panel_bg)
                .text_color(panel_fg)
                .text_sm()
                .line_height(px(20.0))
                .shadow(fade_shadow(panel_shadow, panel.value))
                .opacity(panel.value.clamp(0.0, 1.0))
                // Only the open panel takes the pointer; one fading out would report hover it
                // can never take back once unmounted.
                .when(open.is_some(), |this| {
                    this.on_hover(move |hovered, window, cx| {
                        set_hover(&hover_state, &hover_emit, false, *hovered, window, cx)
                    })
                    // A mousedown on a trigger is left to its click handler, or it would close
                    // here and reopen on mouseup.
                    .on_mouse_down_out(move |event, window, cx| {
                        if !all_triggers.iter().any(|b| b.contains(&event.position)) {
                            if let Some(emit) = &outside_emit {
                                emit(&None, window, cx);
                            }
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "escape" {
                            if let Some(emit) = &escape_emit {
                                emit(&None, window, cx);
                            }
                            cx.stop_propagation();
                        }
                    })
                })
                .children(layers);
            // Base UI's `before:` strip over the gap, so crossing from the trigger to the panel
            // never counts as leaving the menu.
            let bridge = div()
                .id("nav-bridge")
                .w(px(geometry.width * scale))
                .h(SIDE_OFFSET)
                .when(open.is_some(), |this| {
                    this.on_hover(move |hovered, window, cx| {
                        set_hover(&bridge_state, &bridge_emit, true, *hovered, window, cx)
                    })
                });
            deferred(
                anchored()
                    .position_mode(AnchoredPositionMode::Window)
                    .position(point(px(left), row.bottom()))
                    .snap_to_window_with_margin(px(8.0))
                    .child(div().flex().flex_col().child(bridge).child(panel_box)),
            )
            .with_priority(1)
        });

        div()
            .id(self.id)
            .flex()
            .child(
                div()
                    .flex()
                    .items_center()
                    .on_children_prepainted(move |bounds, _, cx| {
                        state.update(cx, |state, cx| {
                            if state.trigger_bounds != bounds {
                                state.trigger_bounds = bounds;
                                cx.notify();
                            }
                        });
                    })
                    .children(triggers),
            )
            .children(popup)
    }
}

/// A link inside a panel: a title with an optional two-line description, like the `ListItem`
/// in shadcn's demo, or an icon and a label.
#[derive(IntoElement)]
pub struct NavigationMenuLink {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<&'static [u8]>,
    on_click: Option<ClickHandler>,
}

impl NavigationMenuLink {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            icon: None,
            on_click: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A 16px icon before the title, from [`crate::icons`].
    pub fn icon(mut self, icon: &'static [u8]) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for NavigationMenuLink {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (muted, fg, muted_fg) = (theme.muted, theme.foreground, theme.muted_foreground);

        // `p-2 rounded-md` inside a panel, with a muted fill on hover.
        let link = div()
            .id(self.id)
            .flex()
            .gap_2()
            .p_2()
            .rounded(theme.radius_md())
            .text_sm()
            .line_height(px(20.0))
            .cursor_pointer()
            .hover(move |style| style.bg(muted))
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            });
        match self.description {
            Some(description) => link.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().font_weight(FontWeight::MEDIUM).line_height(px(14.0)).child(self.title))
                    .child(div().text_color(muted_fg).line_clamp(2).text_ellipsis().child(description)),
            ),
            None => link
                .items_center()
                .when_some(self.icon, |this, icon| {
                    this.child(svg().data(icon).flex_none().size(px(16.0)).text_color(fg))
                })
                .child(self.title),
        }
    }
}
