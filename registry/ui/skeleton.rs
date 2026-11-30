use std::time::Duration;

use gpui::{
    div, prelude::*, pulsating_between, Animation, AnimationExt, App, ElementId, Refineable,
    StyleRefinement, Window,
};

use crate::theme::ActiveTheme;

const PULSE: Duration = Duration::from_secs(2);

/// A pulsing placeholder shown while content loads. Size and shape it like any div:
/// `Skeleton::new("avatar").size(px(48.0)).rounded_full()`.
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    style: StyleRefinement,
}

impl Skeleton {
    /// Each skeleton needs its own id: GPUI keys the pulse animation by it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut block = div().flex_none().rounded(theme.radius).bg(theme.muted);
        // Caller styles go on top of the defaults, so `.rounded_full()` wins over the radius.
        block.style().refine(&self.style);

        block.with_animation(
            self.id,
            // Synced so every skeleton on screen pulses together, like CSS `animate-pulse`.
            Animation::new(PULSE)
                .repeat_synced()
                .with_easing(pulsating_between(0.5, 1.0)),
            |block, opacity| block.opacity(opacity),
        )
    }
}
