use std::time::Duration;

use gpui::{
    prelude::*, px, svg, App, Hsla, Pixels, TimedTransformation, Transformation, Window,
};

use crate::theme::ActiveTheme;

/// Lucide's `loader-circle`. GPUI paints SVGs as a mask tinted with the text color,
/// so the stroke color here only needs to be opaque.
const LOADER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-6.219-8.56"/></svg>"#;

const TURN: Duration = Duration::from_millis(1000);

#[derive(Clone, Copy, Default, PartialEq)]
pub enum SpinnerSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// A rotating loading indicator. It holds still when the platform asks for reduced motion.
#[derive(IntoElement, Default)]
pub struct Spinner {
    size: SpinnerSize,
    color: Option<Hsla>,
    icon: Option<&'static [u8]>,
}

impl Spinner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    /// Defaults to the theme foreground. Set it to match the surface the spinner sits on,
    /// such as `theme.primary_foreground` inside a primary button.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Spins a different SVG instead of Lucide's `loader-circle`. Draw it in an opaque stroke
    /// or fill; the spinner tints it with its color.
    pub fn icon(mut self, svg: &'static [u8]) -> Self {
        self.icon = Some(svg);
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size: Pixels = match self.size {
            SpinnerSize::Sm => px(12.0),
            SpinnerSize::Md => px(16.0),
            SpinnerSize::Lg => px(24.0),
        };

        // A timed transformation spins the already-painted sprite each frame instead of
        // re-rendering the view, so a spinner costs nothing while the rest of the UI idles.
        svg()
            .data(self.icon.unwrap_or(LOADER))
            .flex_none()
            .size(size)
            .text_color(self.color.unwrap_or(cx.theme().foreground))
            .with_timed_transformation(TimedTransformation::rotation(TURN, Transformation::default()))
    }
}
