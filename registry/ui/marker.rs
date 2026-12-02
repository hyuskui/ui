use std::time::Duration;

use gpui::{
    div, prelude::*, pulsating_between, px, Animation, AnimationExt, AnyElement, App, ClickEvent,
    ElementId, SharedString, Window,
};

use crate::theme::ActiveTheme;
use crate::ui::shimmer::Shimmer;

/// Children other than a label can't be swept glyph by glyph, so they pulse instead.
const PULSE: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, Default, PartialEq)]
pub enum MarkerVariant {
    /// An inline status or note.
    #[default]
    Default,
    /// The default marker with a line under the row.
    Border,
    /// A centered label with a divider line on each side.
    Separator,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// An inline status, system note or labeled separator in a conversation, such as
/// "Explored 4 files" or "Today". Children are the text.
#[derive(IntoElement)]
pub struct Marker {
    id: ElementId,
    variant: MarkerVariant,
    icon: Option<AnyElement>,
    label: Option<SharedString>,
    shimmer: bool,
    column: bool,
    link: bool,
    children: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl Marker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: MarkerVariant::default(),
            icon: None,
            label: None,
            shimmer: false,
            column: false,
            link: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: MarkerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// A 16px icon before the text, such as a check or a `Spinner`. SVGs don't inherit the
    /// text color, so give them `theme.muted_foreground`.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// The marker's text. Unlike children, a label can shimmer glyph by glyph.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Stacks the icon above the text, both centered.
    pub fn column(mut self, column: bool) -> Self {
        self.column = column;
        self
    }

    /// Shimmers the text while something is still streaming, e.g. "Thinking...": a light band
    /// sweeps across a `label`; other children pulse.
    pub fn shimmer(mut self, shimmer: bool) -> Self {
        self.shimmer = shimmer;
        self
    }

    /// Underlines the text, for a marker that links somewhere. Pair it with `on_click`.
    pub fn link(mut self, link: bool) -> Self {
        self.link = link;
        self
    }

    /// Makes the marker a button: the text brightens on hover.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl ParentElement for Marker {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Marker {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (muted_fg, fg, border) = (theme.muted_foreground, theme.foreground, theme.border);
        let separator = self.variant == MarkerVariant::Separator;
        let rule = || div().flex_1().min_w_0().h(px(1.0)).bg(border);

        let (fixed, link) = (separator || self.column, self.link);
        let content = div()
            .id("content")
            .min_w_0()
            .when(fixed, |this| this.flex_none())
            .when(link, |this| this.underline());
        let content = match (self.shimmer, self.label) {
            (true, Some(label)) => Shimmer::new("content", label)
                .min_w_0()
                .when(fixed, |this| this.flex_none())
                .when(link, |this| this.underline())
                .into_any_element(),
            (true, None) => content
                .children(self.children)
                .with_animation(
                    "shimmer",
                    Animation::new(PULSE).repeat().with_easing(pulsating_between(0.4, 1.0)),
                    |this, opacity| this.opacity(opacity),
                )
                .into_any_element(),
            (false, label) => content.children(label).children(self.children).into_any_element(),
        };

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .w_full()
            .min_h(px(16.0))
            .when(self.column, |this| this.flex_col().justify_center())
            .text_sm()
            .line_height(px(20.0))
            .text_color(muted_fg)
            .when(self.variant == MarkerVariant::Border, |this| {
                this.border_b_1().border_color(border).pb_2()
            })
            .when(separator, |this| this.child(rule().mr_1()))
            .when_some(self.icon, |this, icon| {
                this.child(div().flex().flex_none().size(px(16.0)).child(icon))
            })
            .child(content)
            .when(separator, |this| this.child(rule().ml_1()))
            .when_some(self.on_click, |this, handler| {
                this.cursor_pointer()
                    .hover(move |style| style.text_color(fg))
                    .on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}
