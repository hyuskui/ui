use std::{rc::Rc, sync::Arc};

use gpui::{
    div, point, prelude::*, px, AnyElement, App, BoxShadow, ElementId, FocusHandle, FontWeight,
    MouseButton, Pixels, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::dialog::{drawer_ease, Modal, ModalMotion, ModalPlacement, ModalTransition, Presence};

/// Side drawers follow shadcn's `w-3/4 sm:w-[24rem]`.
const SIDE_WIDTH: f32 = 384.0;
/// Top and bottom drawers stop 6rem short of the window's height.
const HEIGHT_GAP: f32 = 96.0;

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// The window edge a [`Drawer`] slides in from.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum DrawerSide {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

/// How a [`Drawer`] looks.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum DrawerStyle {
    /// shadcn's default (nova) drawer: flush with its edge, rounded on the inner corners, a
    /// border on the inner edge and a faint backdrop.
    #[default]
    Nova,
    /// shadcn's Rhea drawer, the one on its docs page: a card floating 8px in from the window
    /// with 24px corners, a large shadow and a darker backdrop.
    Rhea,
}

/// Where a top or bottom [`Drawer`] can rest, as its visible height.
#[derive(Clone, Copy, PartialEq)]
pub enum DrawerSnapPoint {
    /// A fixed height, such as shadcn's `"31rem"`.
    Height(Pixels),
    /// A fraction of the drawer's full height; `1.0` is fully open.
    Fraction(f32),
}

/// How long the back drawer's content fades while another drawer covers it, and its curve.
const COVERED_FADE: std::time::Duration = std::time::Duration::from_millis(300);
fn covered_fade_ease(t: f32) -> f32 {
    crate::ui::dialog::cubic_bezier(0.45, 1.005, 0.0, 1.005, t)
}
/// How far each covered drawer peeks out from behind the one in front (`--peek`).
const STACK_PEEK: f32 = 16.0;
/// How much smaller each covered drawer draws (`--stack-step`).
const STACK_STEP: f32 = 0.05;

/// The back drawer's animation toward and away from being covered.
#[derive(Default)]
struct Covered {
    stack: Presence,
    fade: Presence,
}

/// A panel that slides in from a window edge (the bottom by default, see `side`).
/// The parent owns `open`, and every way of closing goes through `on_open_change`: the backdrop,
/// Escape, a footer button, or swiping the drawer toward its edge (from the handle, with a mouse).
#[derive(IntoElement)]
pub struct Drawer {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
    side: DrawerSide,
    style: DrawerStyle,
    show_swipe_handle: bool,
    snap_points: Vec<DrawerSnapPoint>,
    covered: bool,
    nested: bool,
    initial_focus: Option<FocusHandle>,
    modal: bool,
    close_on_outside_click: bool,
    on_open_change: Option<OpenChangeHandler>,
}

impl Drawer {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            title: None,
            description: None,
            children: Vec::new(),
            footer: None,
            side: DrawerSide::default(),
            style: DrawerStyle::default(),
            show_swipe_handle: false,
            snap_points: Vec::new(),
            covered: false,
            nested: false,
            initial_focus: None,
            modal: true,
            close_on_outside_click: true,
            on_open_change: None,
        }
    }

    /// Clicking this element asks the parent to open the drawer.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Actions pinned to the bottom of the drawer, stacked full width.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// The window edge the drawer slides in from. Left and right drawers fill the window's
    /// height at up to 384px wide; top and bottom ones fit their content.
    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    pub fn style(mut self, style: DrawerStyle) -> Self {
        self.style = style;
        self
    }

    /// Shows the grab bar on the drawer's inner edge.
    pub fn show_swipe_handle(mut self, show: bool) -> Self {
        self.show_swipe_handle = show;
        self
    }

    /// Resting places for a top or bottom drawer. It opens at the first, at its full height
    /// (the window less 6rem) but shifted so only that much shows, and a drag settles on the
    /// nearest one (or dismisses it). The backdrop stays at least half strength.
    pub fn snap_points(mut self, points: impl IntoIterator<Item = DrawerSnapPoint>) -> Self {
        self.snap_points = points.into_iter().collect();
        self
    }

    /// Another drawer is open on top of this one: it draws 5% smaller, shifted 16px back from
    /// the front one, dimmed, with its content faded out, like Base UI's drawer stack.
    pub fn covered(mut self, covered: bool) -> Self {
        self.covered = covered;
        self
    }

    /// This drawer opens over another drawer, so it adds no second backdrop.
    pub fn nested(mut self, nested: bool) -> Self {
        self.nested = nested;
        self
    }

    /// Focuses this handle, such as a form's first input, when the drawer opens.
    pub fn initial_focus(mut self, handle: FocusHandle) -> Self {
        self.initial_focus = Some(handle);
        self
    }

    /// `false` leaves the page behind undimmed and clickable while the drawer is open. A click
    /// outside still closes it unless `close_on_outside_click(false)`.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// `false` keeps the drawer open when the user clicks outside it; Escape and your own buttons
    /// still close it. Pair it with `modal(false)` to let people work on the page meanwhile.
    pub fn close_on_outside_click(mut self, close: bool) -> Self {
        self.close_on_outside_click = close;
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let viewport = window.viewport_size();
        // Callers often reset the side as they close (`open_on: None`), so keep sliding out
        // on the side the drawer opened on.
        let opened_side = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone()), "side".into()),
            cx,
            |_, _| self.side,
        );
        let side = if self.open {
            opened_side.update(cx, |side, _| *side = self.side);
            self.side
        } else {
            *opened_side.read(cx)
        };
        let covered_state = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone()), "covered".into()),
            cx,
            |_, _| Covered::default(),
        );
        let (stack, fade, moving) = covered_state.update(cx, |state, cx| {
            let enter = ModalTransition::DRAWER.enter;
            let (stack, a) = state.stack.update(self.covered, enter, ModalTransition::DRAWER.exit, drawer_ease, cx);
            let (fade, b) = state.fade.update(self.covered, COVERED_FADE, COVERED_FADE, covered_fade_ease, cx);
            (stack, fade.clamp(0.0, 1.0), a || b)
        });
        if moving && !cx.reduce_motion() {
            window.request_animation_frame();
        }
        let theme = cx.theme();
        let rhea = self.style == DrawerStyle::Rhea;
        let dark = theme.background.l < 0.5;
        let horizontal = matches!(side, DrawerSide::Left | DrawerSide::Right);
        // Rhea floats the panel `m-2` in from every window edge.
        let inset = if rhea { px(8.0) } else { px(0.0) };
        let max_height = viewport.height - px(HEIGHT_GAP);
        let snaps: Vec<Pixels> = if horizontal {
            Vec::new()
        } else {
            self.snap_points
                .iter()
                .map(|point| match *point {
                    DrawerSnapPoint::Height(height) => height.min(max_height),
                    DrawerSnapPoint::Fraction(fraction) => max_height * fraction.clamp(0.0, 1.0),
                })
                .collect()
        };
        let snapped = !snaps.is_empty();

        // Rhea's `rounded-[min(var(--radius-4xl),24px)]`; nova's `rounded-*-xl`.
        let corner = if rhea { theme.radius_4xl().min(px(24.0)) } else { theme.radius_xl() };

        let handle = self.show_swipe_handle.then(|| {
            // nova's bar is `w-24 h-1`; Rhea's is 100 x 6.
            let (long, short) = if rhea { (px(100.0), px(6.0)) } else { (px(96.0), px(4.0)) };
            let bar = div().flex_none().rounded_full().bg(theme.muted);
            if horizontal {
                div()
                    .flex()
                    .flex_none()
                    .w(px(12.0))
                    .h_full()
                    .items_center()
                    .map(|this| if side == DrawerSide::Left { this.justify_start() } else { this.justify_end() })
                    .child(bar.w(short).h(long))
            } else {
                div()
                    .flex()
                    .flex_none()
                    .h(px(12.0))
                    .w_full()
                    .justify_center()
                    .map(|this| if side == DrawerSide::Top { this.items_start() } else { this.items_end() })
                    .child(bar.w(long).h(short))
            }
        });

        // As on shadcn's page, a mouse drags the drawer by its handle, not its content (where a
        // press selects text or works a control), so presses here don't reach the swipe.
        let content = div()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .when(self.title.is_some() || self.description.is_some(), |this| {
                this.child(
                    div()
                        .flex()
                        .flex_none()
                        .flex_col()
                        // nova's header is `gap-0.5`; Rhea's is `md:gap-1.5`.
                        .gap(if rhea { px(6.0) } else { px(2.0) })
                        .p_4()
                        .pb_0()
                        .when(!horizontal, |this| this.items_center().text_center())
                        .when_some(self.title, |this, title| {
                            this.child(
                                div()
                                    .text_base()
                                    .line_height(px(24.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(title),
                            )
                        })
                        .when_some(self.description, |this, description| {
                            this.child(div().text_sm().line_height(px(20.0)).text_color(theme.muted_foreground).child(description))
                        }),
                )
            })
            .when(!self.children.is_empty(), |this| {
                this.child(div().flex().flex_col().flex_1().min_h_0().p_4().children(self.children))
            })
            .when_some(self.footer, |this, footer| {
                this.child(div().flex().flex_none().flex_col().gap_2().p_4().pt_0().mt_auto().child(footer))
            });

        let width = if horizontal { (viewport.width * 0.75).min(px(SIDE_WIDTH)) } else { viewport.width - inset * 2.0 };
        // On a phone the modal layer keeps a side drawer clear of the status bar and home indicator.
        let safe = crate::touch::safe_area(window, cx);
        let height = if horizontal {
            Some(viewport.height - safe.top - safe.bottom - inset * 2.0)
        } else {
            snapped.then_some(max_height)
        };
        // GPUI can't scale, so the covered drawer is laid out 5% smaller, keeps its edge-facing
        // side, and moves back by 5% of its size plus the peek; its content is hidden anyway.
        let shrink = 1.0 - STACK_STEP * stack;
        let along = if horizontal { width } else { height.unwrap_or(max_height) };
        let back = (along * STACK_STEP + px(STACK_PEEK)) * stack;
        let cross_extent = if horizontal { height.unwrap_or(max_height) } else { width };
        let cross_gap = cross_extent * (STACK_STEP / 2.0) * stack;
        let panel = div()
            .flex()
            .relative()
            .when(!horizontal, |this| this.flex_col())
            .bg(theme.card)
            .text_color(theme.foreground)
            .text_sm()
            .map(|this| {
                if rhea {
                    // Rhea's border matches the panel in light mode and is the usual faint
                    // border in dark mode; it keeps the content 1px in either way.
                    this.border_1()
                        .border_color(if dark { theme.border } else { theme.card })
                        .rounded(corner)
                        .shadow(shadow_xl())
                } else {
                    let this = this.border_color(theme.border);
                    match side {
                        DrawerSide::Bottom => this.border_t_1().rounded_t(corner),
                        DrawerSide::Top => this.border_b_1().rounded_b(corner),
                        DrawerSide::Left => this.border_r_1().rounded_r(corner),
                        DrawerSide::Right => this.border_l_1().rounded_l(corner),
                    }
                }
            })
            .w(width * shrink)
            .map(|this| match height {
                Some(height) => this.h(height * shrink),
                None => this.max_h(max_height),
            })
            .flex_none()
            .m(inset)
            .map(|this| match side {
                DrawerSide::Right => this.mr(inset + back).mt(inset + cross_gap),
                DrawerSide::Left => this.ml(inset + back).mt(inset + cross_gap),
                DrawerSide::Bottom => this.mb(inset + back).ml(inset + cross_gap),
                DrawerSide::Top => this.mt(inset + back).ml(inset + cross_gap),
            })
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .when(!horizontal, |this| this.flex_col())
                    .opacity(1.0 - fade)
                    .map(|this| match side {
                        // The handle sits on the inner edge: after the content for top and left drawers.
                        DrawerSide::Top | DrawerSide::Left => this.child(content).children(handle),
                        _ => this.children(handle).child(content),
                    }),
            )
            // `brightness(0.95)` on the covered drawer.
            .when(stack > 0.0, |this| {
                this.child(div().absolute().inset_0().rounded(corner).bg(gpui::black().opacity(STACK_STEP * stack)))
            });

        let placement = match side {
            DrawerSide::Top => ModalPlacement::Top,
            DrawerSide::Bottom => ModalPlacement::Bottom,
            DrawerSide::Left => ModalPlacement::Left,
            DrawerSide::Right => ModalPlacement::Right,
        };
        // Base UI moves the panel its size plus its inset plus 2px. The measured size already
        // holds the inset twice (the margin on both sides), so take one back off.
        let transition = ModalTransition {
            motion: ModalMotion::Slide(px(2.0) - inset),
            ..ModalTransition::DRAWER
        };
        // Rhea darkens to 30%, nova to 10%.
        let scrim = gpui::black().opacity(if rhea { 0.3 } else { 0.1 });
        // Snap offsets count from fully open toward the edge.
        let snap_offsets = snaps.iter().map(|&visible| (max_height - visible).max(px(0.0))).collect();

        Modal::new(self.id, self.open)
            .placement(placement)
            .transition(transition)
            .scrim_color(scrim)
            .swipe_to_dismiss(snap_offsets, inset)
            .modal(self.modal && !self.nested)
            .when_some(self.initial_focus, |this, focus| this.initial_focus(focus))
            // A covered drawer sits behind another: clicks in the front drawer land outside it, and
            // must not close it.
            .close_on_outside_click(self.close_on_outside_click && !self.covered)
            .when_some(self.trigger, |this, trigger| this.trigger(trigger))
            .when_some(self.on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .panel(panel)
    }
}

/// Tailwind's `shadow-xl`.
fn shadow_xl() -> Vec<BoxShadow> {
    [(20.0, 25.0, -5.0), (8.0, 10.0, -6.0)]
        .into_iter()
        .map(|(y, blur, spread)| BoxShadow {
            color: gpui::black().opacity(0.1),
            offset: point(px(0.0), px(y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        })
        .collect()
}
