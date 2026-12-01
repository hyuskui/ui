use std::{ops::Range, time::Duration};

use gpui::{
    div, prelude::*, pulsating_between, px, Animation, AnimationExt, AnyElement, App, ClickEvent,
    ElementId, HighlightStyle, SharedString, StyledText, Window,
};

use crate::theme::ActiveTheme;

/// One sweep of shadcn's `shimmer` across a label (2s, linear).
const SHIMMER: Duration = Duration::from_millis(2000);
/// The shimmer band fades the text to this share of its alpha at its center.
const SHIMMER_FLOOR: f32 = 0.2;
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (muted_fg, fg, border) = (theme.muted_foreground, theme.foreground, theme.border);
        let separator = self.variant == MarkerVariant::Separator;
        let rule = || div().flex_1().min_w_0().h(px(1.0)).bg(border);

        let content = div()
            .id("content")
            .min_w_0()
            .when(separator || self.column, |this| this.flex_none())
            .when(self.link, |this| this.underline());
        let content = match (self.shimmer, self.label) {
            (true, Some(label)) => shimmer(content, label, window).into_any_element(),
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

/// shadcn's `shimmer`: a band where the text fades to a fifth of its alpha sweeps left to right
/// every 2s. GPUI can't clip a gradient to text, so each glyph takes the gradient's alpha at its
/// center. The band is `3ch + 40px` to each side of its center and travels from one band-width
/// before the text to one past its end.
fn shimmer(content: gpui::Stateful<gpui::Div>, text: SharedString, window: &mut Window) -> impl IntoElement {
    let style = window.text_style();
    let font_size = px(14.0);
    let shape = |text: SharedString, window: &mut Window| {
        let run = style.to_run(text.len());
        window.text_system().shape_line(text, font_size, &[run], None)
    };
    // One line: shaping a newline would trip `shape_line`'s assertion.
    let line = shape(text.replace(['\n', '\r'], " ").into(), window);
    let ch = f32::from(shape("0".into(), window).width);
    let width = f32::from(line.width);
    let spread = 3.0 * ch + 40.0;
    let glyphs: Vec<(Range<usize>, f32)> = text
        .char_indices()
        .map(|(start, c)| {
            let end = start + c.len_utf8();
            let center = (f32::from(line.x_for_index(start)) + f32::from(line.x_for_index(end))) / 2.0;
            (start..end, center)
        })
        .collect();

    content.with_animation("shimmer", Animation::new(SHIMMER).repeat(), move |this, t| {
        let band = -spread + t * (width + 2.0 * spread);
        let highlights = glyphs.iter().filter_map(|(range, x)| {
            let distance = (x - band).abs();
            (distance < spread).then(|| {
                let alpha = SHIMMER_FLOOR + (1.0 - SHIMMER_FLOOR) * distance / spread;
                // Fades the current color, so it follows the marker's (and a hover's) color.
                let style = HighlightStyle { fade_out: Some(1.0 - alpha), ..Default::default() };
                (range.clone(), style)
            })
        });
        this.child(StyledText::new(text.clone()).with_highlights(highlights.collect::<Vec<_>>()))
    })
}
