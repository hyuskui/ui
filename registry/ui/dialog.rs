use std::{rc::Rc, time::Duration};

use gpui::{
    anchored, deferred, div, ease_out_quint, point, prelude::*, px, Animation, AnimationExt,
    AnyElement, App, ElementId, FocusHandle, FontWeight, SharedString, Window,
};

use crate::theme::ActiveTheme;

const FADE: Duration = Duration::from_millis(150);

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// Where a [`Modal`] puts its panel inside the window.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum ModalPlacement {
    #[default]
    Center,
    Top,
    Bottom,
    Left,
    Right,
}

/// The modal layer shared by dialog, alert dialog, sheet and drawer: a scrim over the whole
/// window, a panel that takes keyboard focus, and Escape / outside-click dismissal.
/// The parent owns `open`; the layer only asks to close through `on_open_change(false)`.
#[derive(IntoElement)]
pub struct Modal {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    panel: Option<AnyElement>,
    placement: ModalPlacement,
    close_on_outside_click: bool,
    modal: bool,
    on_open_change: Option<OpenChangeHandler>,
}

/// The focus handle has to live across frames: Escape only reaches the focused element's path.
struct ModalState {
    focus: FocusHandle,
    was_open: bool,
}

impl Modal {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            panel: None,
            placement: ModalPlacement::default(),
            close_on_outside_click: true,
            modal: true,
            on_open_change: None,
        }
    }

    /// Clicking this element asks the parent to open the modal.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn panel(mut self, panel: impl IntoElement) -> Self {
        self.panel = Some(panel.into_any_element());
        self
    }

    pub fn placement(mut self, placement: ModalPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Alert dialogs turn this off so a stray click can't dismiss a required decision.
    pub fn close_on_outside_click(mut self, close: bool) -> Self {
        self.close_on_outside_click = close;
        self
    }

    /// `false` drops the scrim so the page behind stays visible and clickable while the panel is
    /// open. A click outside the panel still closes it unless `close_on_outside_click(false)`.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| ModalState {
            focus: cx.focus_handle(),
            was_open: false,
        });
        let (focus, just_opened) = state.update(cx, |state, _| {
            let just_opened = open && !state.was_open;
            state.was_open = open;
            (state.focus.clone(), just_opened)
        });
        if just_opened {
            // Deferred content joins the dispatch tree a frame late; Zed's modals wait two frames.
            let focus = focus.clone();
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |window, cx| window.focus(&focus, cx));
            });
        }

        let on_open_change = self.on_open_change;

        let trigger = self.trigger.map(|trigger| {
            let handler = on_open_change.clone();
            div()
                .id("modal-trigger")
                .when_some(handler, |this, handler| {
                    this.on_click(move |_, window, cx| handler(&true, window, cx))
                })
                .child(trigger)
        });

        if open && self.panel.is_some() {
            crate::theme::mark_overlay(cx);
        }
        let layer = self.panel.filter(|_| open).map(|panel| {
            // The layer is sized to the window rather than `size_full`: it renders wherever the
            // modal sits in the tree, which is usually inside a smaller, padded container.
            let viewport = window.viewport_size();
            let close_outside = on_open_change.clone().filter(|_| self.close_on_outside_click);
            let escape = on_open_change.clone();

            let panel = div()
                .occlude()
                .track_focus(&focus)
                .on_mouse_down_out(move |_, window, cx| {
                    if let Some(close) = &close_outside {
                        close(&false, window, cx);
                    }
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        if let Some(escape) = &escape {
                            escape(&false, window, cx);
                        }
                        cx.stop_propagation();
                    }
                })
                .child(panel);

            let scrim = self.modal.then(|| {
                div()
                    .id("modal-scrim")
                    .absolute()
                    .inset_0()
                    .occlude()
                    // Black at 50% (shadcn's bg-black/50) dims both themes; a theme color would vanish over a light page.
                    .bg(gpui::black().opacity(0.5))
                    .with_animation(
                        "modal-scrim-fade",
                        Animation::new(FADE).with_easing(ease_out_quint()),
                        |scrim, t| scrim.opacity(t),
                    )
            });

            let layout = div().relative().flex().w(viewport.width).h(viewport.height);
            let layout = match self.placement {
                ModalPlacement::Center => layout.items_center().justify_center().p_4(),
                ModalPlacement::Top => layout.flex_col().justify_start(),
                ModalPlacement::Bottom => layout.flex_col().justify_end(),
                ModalPlacement::Left => layout.justify_start(),
                ModalPlacement::Right => layout.justify_end(),
            };

            deferred(
                anchored()
                    .position(point(px(0.0), px(0.0)))
                    .child(layout.children(scrim).child(panel)),
            )
            .with_priority(2)
        });

        div().id(self.id).children(trigger).children(layer)
    }
}

/// The small "×" in a modal's top-right corner.
pub fn close_button(
    id: impl Into<ElementId>,
    handler: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .id(id.into())
        .absolute()
        .top(px(12.0))
        .right(px(12.0))
        .size(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .text_color(theme.foreground)
        .text_lg()
        .opacity(0.7)
        .cursor_pointer()
        .hover(|style| style.opacity(1.0))
        .on_click(move |_, window, cx| handler(window, cx))
        .child("×")
}

/// A centered window over a dimmed page. The parent owns `open`.
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
    show_close_button: bool,
    on_open_change: Option<OpenChangeHandler>,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            title: None,
            description: None,
            children: Vec::new(),
            footer: None,
            show_close_button: true,
            on_open_change: None,
        }
    }

    /// Clicking this element asks the parent to open the dialog.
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

    /// Right-aligned actions under the body.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// `false` hides the "×" in the top-right corner; the dialog then closes through Escape, an
    /// outside click, or a button of your own.
    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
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

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let has_header = self.title.is_some() || self.description.is_some();
        let on_open_change = self.on_open_change;

        let close = on_open_change.clone();
        let panel = div()
            .relative()
            .flex()
            .flex_col()
            .gap_4()
            .w(px(448.0))
            .p_6()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .shadow_lg()
            .when(has_header, |this| {
                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .when(self.show_close_button, |this| this.pr_6())
                        .when_some(self.title, |this, title| {
                            this.child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .line_height(px(20.0))
                                    .child(title),
                            )
                        })
                        .when_some(self.description, |this, description| {
                            this.child(
                                div()
                                    .text_sm()
                                    .text_color(theme.muted_foreground)
                                    .child(description),
                            )
                        }),
                )
            })
            .children(self.children)
            .when_some(self.footer, |this, footer| {
                this.child(div().flex().justify_end().gap_2().child(footer))
            })
            .when(self.show_close_button, |this| {
                this.child(close_button(
                    "dialog-close",
                    move |window, cx| {
                        if let Some(close) = &close {
                            close(&false, window, cx);
                        }
                    },
                    cx,
                ))
            })
            .with_animation(
                "dialog-fade",
                Animation::new(FADE).with_easing(ease_out_quint()),
                |panel, t| panel.opacity(t).top(px(8.0) * (1.0 - t)),
            );

        Modal::new(self.id, self.open)
            .when_some(self.trigger, |this, trigger| this.trigger(trigger))
            .when_some(on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .panel(panel)
    }
}
