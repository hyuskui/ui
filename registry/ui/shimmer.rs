use std::{ops::Range, time::Duration};

use gpui::{
    div, prelude::*, Animation, AnimationExt, App, ElementId, HighlightStyle, Hsla, Pixels, Refineable, SharedString,
    StyleRefinement, StyledText, Window,
};

/// One sweep, like shadcn's `--shimmer-duration` default (2s, linear).
const DURATION: Duration = Duration::from_millis(2000);
/// Without a color, the band fades the text to this share of its alpha at its center.
const FLOOR: f32 = 0.2;
/// shadcn's `--shimmer-spread` is `3ch + 40px`: three digit widths plus this.
const SPREAD_EXTRA: f32 = 40.0;

/// shadcn's `shimmer` utility: a highlight band sweeps across text while something is still
/// streaming, e.g. `Shimmer::new("status", "Generating response…")`. The band is derived from
/// the text's own color, so it follows `text_color` and a parent's hover color.
///
/// shadcn clips a moving gradient to the glyphs with `background-clip: text`. GPUI can't clip a
/// gradient to text, so each glyph takes the gradient's value at its center instead. That's also
/// why there is no `angle`: a glyph gets one color, so a tilted band has no vertical extent to
/// show. Style it like a div (`text_sm()`, `text_color()`, `truncate()`); it's one line.
///
/// The `id` keys the animation: give siblings different ids, and change it (e.g.
/// `("done", replays)`) to restart a [`once`](Self::once) sweep. Reduced motion shows plain text.
#[derive(IntoElement)]
pub struct Shimmer {
    id: ElementId,
    text: SharedString,
    duration: Duration,
    spread: Option<Pixels>,
    once: bool,
    reverse: bool,
    color: Option<Hsla>,
    enabled: bool,
    style: StyleRefinement,
}

impl Shimmer {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            duration: DURATION,
            spread: None,
            once: false,
            reverse: false,
            color: None,
            enabled: true,
            style: StyleRefinement::default(),
        }
    }

    /// One sweep's length, like `shimmer-duration-<ms>`. Defaults to 2s.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// How far the band reaches to each side of its center, like `shimmer-spread-<n>`. Defaults
    /// to `3ch + 40px` at the text's size.
    pub fn spread(mut self, spread: impl Into<Pixels>) -> Self {
        self.spread = Some(spread.into());
        self
    }

    /// Sweeps once and stops, like `shimmer-once`, e.g. to mark a finished response.
    pub fn once(mut self) -> Self {
        self.once = true;
        self
    }

    /// Sweeps right to left, like `shimmer-reverse`.
    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    /// Tints the band with a color instead of fading the text, like `shimmer-color-<color>`.
    /// Its alpha is the tint's strength at the band's center, as with `blue-500/60`.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// `false` shows the text without the sweep, like `shimmer-none`, e.g. once a stream ends.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl Styled for Shimmer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Shimmer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div().id(self.id);
        root.style().refine(&self.style);
        let text = self.text;
        if !self.enabled || cx.reduce_motion() {
            return root.child(StyledText::new(text)).into_any_element();
        }

        // Measure with the style the text will render in: the inherited one plus our own.
        let mut style = window.text_style();
        style.refine(&self.style.text);
        let font_size = style.font_size.to_pixels(window.rem_size());
        let shape = |text: SharedString, window: &mut Window| {
            let run = style.to_run(text.len());
            window.text_system().shape_line(text, font_size, &[run], None)
        };
        // One line: shaping a newline would trip `shape_line`'s assertion. Both are one byte, so
        // the glyph ranges below still index the original text.
        let line = shape(text.replace(['\n', '\r'], " ").into(), window);
        let ch = f32::from(shape("0".into(), window).width);
        let width = f32::from(line.width);
        let spread = self.spread.map_or(3.0 * ch + SPREAD_EXTRA, f32::from).max(1.0);
        let glyphs: Vec<(Range<usize>, f32)> = text
            .char_indices()
            .map(|(start, c)| {
                let end = start + c.len_utf8();
                let center = (f32::from(line.x_for_index(start)) + f32::from(line.x_for_index(end))) / 2.0;
                (start..end, center)
            })
            .collect();

        let animation = Animation::new(self.duration);
        let animation = if self.once { animation } else { animation.repeat() };
        let (reverse, tint) = (self.reverse, self.color);
        root.with_animation("shimmer", animation, move |this, t| {
            let t = if reverse { 1.0 - t } else { t };
            // The band travels from one spread before the text to one past its end, so a sweep
            // starts and ends on plain text.
            let band = -spread + t * (width + 2.0 * spread);
            let highlights = glyphs.iter().filter_map(|(range, x)| {
                let distance = (x - band).abs();
                (distance < spread).then(|| {
                    // 1 at the band's center, easing linearly to 0 at its edge.
                    let strength = 1.0 - distance / spread;
                    let style = match tint {
                        // A highlight color blends over the text's color.
                        Some(tint) => HighlightStyle {
                            color: Some(tint.opacity(strength)),
                            ..Default::default()
                        },
                        // Fades the current color, so like shadcn's `currentColor` it follows
                        // the text color and a hover color.
                        None => HighlightStyle {
                            fade_out: Some((1.0 - FLOOR) * strength),
                            ..Default::default()
                        },
                    };
                    (range.clone(), style)
                })
            });
            this.child(StyledText::new(text.clone()).with_highlights(highlights.collect::<Vec<_>>()))
        })
        .into_any_element()
    }
}
