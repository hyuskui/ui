use std::{rc::Rc, time::Duration};

use gpui::{
    div, ease_out_quint, prelude::*, px, Animation, AnimationExt, AnyElement, App, ElementId,
    FontWeight, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::dialog::{close_button, Modal, ModalPlacement};

const SLIDE: Duration = Duration::from_millis(300);

type OpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// The window edge a sheet slides in from.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum SheetSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

/// A panel that slides in from a window edge over a dimmed page. The parent owns `open`.
#[derive(IntoElement)]
pub struct Sheet {
    id: ElementId,
    open: bool,
    side: SheetSide,
    trigger: Option<AnyElement>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
    show_close_button: bool,
    on_open_change: Option<OpenChangeHandler>,
}

impl Sheet {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            side: SheetSide::default(),
            trigger: None,
            title: None,
            description: None,
            children: Vec::new(),
            footer: None,
            show_close_button: true,
            on_open_change: None,
        }
    }

    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Clicking this element asks the parent to open the sheet.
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

    /// Actions pinned to the end of the sheet.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// `false` hides the "×" in the top-right corner; the sheet then closes through Escape, the
    /// scrim, or a button of your own.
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

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let viewport = window.viewport_size();
        let side = self.side;
        let vertical = matches!(side, SheetSide::Left | SheetSide::Right);
        // shadcn: three quarters of the window, capped at 24rem.
        let width = (viewport.width * 0.75).min(px(384.0));
        let on_open_change = self.on_open_change;
        let close = on_open_change.clone();

        let panel = div()
            .relative()
            .flex()
            .flex_col()
            .gap_4()
            .bg(theme.background)
            .text_color(theme.foreground)
            .border_color(theme.border)
            .shadow_lg()
            .map(|this| match side {
                SheetSide::Left => this.w(width).h(viewport.height).border_r_1(),
                SheetSide::Right => this.w(width).h(viewport.height).border_l_1(),
                SheetSide::Top => this.w(viewport.width).border_b_1(),
                SheetSide::Bottom => this.w(viewport.width).border_t_1(),
            })
            .when(self.title.is_some() || self.description.is_some(), |this| {
                this.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .p_4()
                        .when(self.show_close_button, |this| this.pr_10())
                        .when_some(self.title, |this, title| {
                            this.child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                        })
                        .when_some(self.description, |this, description| {
                            this.child(div().text_sm().text_color(theme.muted_foreground).child(description))
                        }),
                )
            })
            .child(div().flex().flex_col().gap_4().px_4().children(self.children))
            .when_some(self.footer, |this, footer| {
                this.child(
                    div()
                        .flex()
                        .gap_2()
                        .p_4()
                        .when(vertical, |this| this.mt_auto().flex_col())
                        .child(footer),
                )
            })
            .when(self.show_close_button, |this| {
                this.child(close_button(
                    "sheet-close",
                    move |window, cx| {
                        if let Some(close) = &close {
                            close(&false, window, cx);
                        }
                    },
                    cx,
                ))
            })
            .with_animation(
                ("sheet-slide", side as usize),
                Animation::new(SLIDE).with_easing(ease_out_quint()),
                move |panel, t| {
                    let rest = 1.0 - t;
                    match side {
                        SheetSide::Left => panel.left(-width * rest),
                        SheetSide::Right => panel.left(width * rest),
                        SheetSide::Top => panel.top(-viewport.height * rest),
                        SheetSide::Bottom => panel.top(viewport.height * rest),
                    }
                },
            );

        let placement = match side {
            SheetSide::Top => ModalPlacement::Top,
            SheetSide::Right => ModalPlacement::Right,
            SheetSide::Bottom => ModalPlacement::Bottom,
            SheetSide::Left => ModalPlacement::Left,
        };

        Modal::new(self.id, self.open)
            .placement(placement)
            .when_some(self.trigger, |this, trigger| this.trigger(trigger))
            .when_some(on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .panel(panel)
    }
}
