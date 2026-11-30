use std::{f32::consts::FRAC_PI_2, time::Duration};

use gpui::{
    div, prelude::*, pulsating_between, px, radians, relative, svg, Animation, AnimationExt,
    AnyElement, App, ClickEvent, ElementId, SharedString, Transformation, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::collapsible::Collapsible;

/// One shimmer sweep. GPUI can't mask text with a moving gradient, so the shimmer is a pulse.
const SHIMMER: Duration = Duration::from_millis(1500);
/// Hover group shared by a line and the chevron of the row that toggles it.
const ROW_GROUP: &str = "trace-row";

const CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;

/// A step's progress. A line without a status is done.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum TraceStatus {
    #[default]
    Done,
    /// The title shimmers.
    Running,
    /// Failed work, in the destructive color. Say so in the title too.
    Error,
    /// Not started yet: dimmed.
    Pending,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A list of steps, such as an agent's searches, tool calls and edits.
#[derive(IntoElement, Default)]
pub struct Trace {
    children: Vec<AnyElement>,
}

impl Trace {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for Trace {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Trace {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_2()
            .w_full()
            .min_w_0()
            .children(self.children)
    }
}

/// One step: an icon naming the action, a one-line title and an optional description such
/// as a diff stat or a duration.
#[derive(IntoElement)]
pub struct TraceLine {
    id: ElementId,
    icon: Option<&'static [u8]>,
    title: SharedString,
    description: Option<SharedString>,
    indicator: Option<&'static [u8]>,
    status: TraceStatus,
    on_click: Option<ClickHandler>,
    /// Set when the line is the trigger of a `TraceCollapsible`, which owns the click.
    in_trigger: bool,
}

impl TraceLine {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            title: title.into(),
            description: None,
            indicator: None,
            status: TraceStatus::default(),
            on_click: None,
            in_trigger: false,
        }
    }

    /// A 16px SVG icon before the title, tinted with the line's color.
    pub fn icon(mut self, svg: &'static [u8]) -> Self {
        self.icon = Some(svg);
        self
    }

    /// Secondary text after the title. Unlike the title it never truncates.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A 16px SVG icon right after the title, e.g. an arrow-up-right on an external link.
    pub fn indicator(mut self, svg: &'static [u8]) -> Self {
        self.indicator = Some(svg);
        self
    }

    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = status;
        self
    }

    /// Makes the line a link or the trigger of an overlay: pointer cursor, brighter on hover.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for TraceLine {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let error = self.status == TraceStatus::Error;
        let color = if error {
            theme.destructive
        } else {
            theme.muted_foreground
        };
        let fg = theme.foreground;
        let interactive = self.on_click.is_some() || self.in_trigger;
        // Errors keep their color on hover; everything else brightens to the foreground.
        let brighten = interactive && !error;

        let icon = move |data: &'static [u8]| {
            svg()
                .data(data)
                .flex_none()
                .size(px(16.0))
                .text_color(color)
                .when(brighten, |this| {
                    this.group_hover(ROW_GROUP, move |style| style.text_color(fg))
                })
        };

        let title = div().id("title").min_w_0().truncate().child(self.title);
        let title = if self.status == TraceStatus::Running {
            title
                .with_animation(
                    "shimmer",
                    Animation::new(SHIMMER)
                        .repeat()
                        .with_easing(pulsating_between(0.4, 1.0)),
                    |this, opacity| this.opacity(opacity),
                )
                .into_any_element()
        } else {
            title.into_any_element()
        };

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .max_w_full()
            .min_w_0()
            .text_sm()
            .text_color(color)
            .when(self.status == TraceStatus::Pending, |this| {
                this.opacity(0.6)
            })
            .when(self.on_click.is_some(), |this| {
                this.group(ROW_GROUP).cursor_pointer()
            })
            .when(brighten, |this| {
                this.group_hover(ROW_GROUP, move |style| style.text_color(fg))
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .children(self.icon.map(icon))
            .child(title)
            .children(self.indicator.map(|data| icon(data).ml(px(-4.0))))
            .children(self.description.map(|description| {
                div()
                    .flex_none()
                    .text_color(theme.muted_foreground.opacity(0.7))
                    .child(description)
            }))
    }
}

/// A line that expands to show its detail, such as a command's output or nested steps. The
/// parent view owns `open` and updates it in `on_open_change`.
#[derive(IntoElement)]
pub struct TraceCollapsible {
    id: ElementId,
    open: bool,
    line: TraceLine,
    content: Vec<AnyElement>,
    on_open_change: Option<OpenChangeHandler>,
}

impl TraceCollapsible {
    pub fn new(id: impl Into<ElementId>, open: bool, line: TraceLine) -> Self {
        Self {
            id: id.into(),
            open,
            line,
            content: Vec::new(),
            on_open_change: None,
        }
    }

    /// Receives the *next* open value.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Box::new(handler));
        self
    }
}

impl ParentElement for TraceCollapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for TraceCollapsible {
    fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let error = self.line.status == TraceStatus::Error;
        let chevron_color = if error {
            theme.destructive
        } else {
            theme.muted_foreground
        };
        let fg = theme.foreground;
        self.line.in_trigger = true;
        self.line.on_click = None;

        let chevron = svg()
            .data(CHEVRON_RIGHT)
            .flex_none()
            .size(px(16.0))
            .text_color(chevron_color)
            .when(!error, |this| {
                this.group_hover(ROW_GROUP, move |style| style.text_color(fg))
            })
            .when(self.open, |this| {
                this.with_transformation(Transformation::rotate(radians(FRAC_PI_2)))
            });

        let trigger = div()
            .group(ROW_GROUP)
            .flex()
            .items_center()
            .gap_1()
            .max_w_full()
            .min_w_0()
            .child(self.line)
            .child(chevron);

        let content = div()
            .mt_2()
            .mb_1()
            .ml(px(7.0))
            .pl_4()
            .pr_1()
            .min_w_0()
            .border_l_1()
            .border_color(theme.border)
            .text_sm()
            .line_height(relative(1.625))
            .text_color(theme.muted_foreground)
            .children(self.content);

        let collapsible = Collapsible::new(self.id, self.open)
            .trigger(trigger)
            .content(content);
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .child(match self.on_open_change {
                Some(handler) => collapsible.on_open_change(handler),
                None => collapsible,
            })
    }
}
