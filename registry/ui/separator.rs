use gpui::{div, prelude::*, px, App, Window};

use crate::theme::ActiveTheme;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(IntoElement, Default)]
pub struct Separator {
    orientation: Orientation,
}

impl Separator {
    pub fn horizontal() -> Self {
        Self { orientation: Orientation::Horizontal }
    }

    pub fn vertical() -> Self {
        Self { orientation: Orientation::Vertical }
    }
}

impl RenderOnce for Separator {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = div().flex_none().bg(cx.theme().border);
        match self.orientation {
            Orientation::Horizontal => line.w_full().h(px(1.0)),
            Orientation::Vertical => line.h_full().w(px(1.0)),
        }
    }
}
