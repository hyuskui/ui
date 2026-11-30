use gpui::{
    div, prelude::*, px, AnyElement, App, ElementId, FontWeight, Pixels, Window,
};

use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ToggleSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ToggleSize {
    /// Height, which is also the minimum width, so a single glyph renders square.
    pub fn height(self) -> Pixels {
        match self {
            ToggleSize::Sm => px(32.0),
            ToggleSize::Md => px(36.0),
            ToggleSize::Lg => px(40.0),
        }
    }

    pub fn padding_x(self) -> Pixels {
        match self {
            ToggleSize::Sm => px(6.0),
            ToggleSize::Md => px(8.0),
            ToggleSize::Lg => px(10.0),
        }
    }
}

type ToggleHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A two-state button. The parent view owns `pressed` and updates it in `on_toggle`.
/// Content is whatever children you give it: a glyph, an icon, a label, or several.
#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    pressed: bool,
    variant: ToggleVariant,
    size: ToggleSize,
    disabled: bool,
    children: Vec<AnyElement>,
    on_toggle: Option<ToggleHandler>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>, pressed: bool) -> Self {
        Self {
            id: id.into(),
            pressed,
            variant: ToggleVariant::default(),
            size: ToggleSize::default(),
            disabled: false,
            children: Vec::new(),
            on_toggle: None,
        }
    }

    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Receives the *next* pressed value.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

impl ParentElement for Toggle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Toggle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let pressed = self.pressed;
        let disabled = self.disabled;
        let outline = self.variant == ToggleVariant::Outline;
        let (hover_bg, hover_fg) = if outline {
            (theme.accent, theme.accent_foreground)
        } else {
            (theme.muted, theme.muted_foreground)
        };

        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_2()
            .h(self.size.height())
            .min_w(self.size.height())
            .px(self.size.padding_x())
            .rounded(theme.radius)
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            // GPUI paints a shadow's full shape under the element, so an outlined toggle
            // needs an opaque fill where shadcn's is transparent.
            .when(outline, |this| {
                this.border_1().border_color(theme.input).bg(theme.background).shadow_xs()
            })
            .when(pressed, |this| this.bg(theme.accent).text_color(theme.accent_foreground))
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!disabled, |this| {
                this.cursor_pointer()
                    .hover(move |style| style.bg(hover_bg).text_color(hover_fg))
            })
            .when_some(self.on_toggle.filter(|_| !disabled), |this, handler| {
                this.on_click(move |_, window, cx| handler(&!pressed, window, cx))
            })
            .children(self.children)
    }
}
