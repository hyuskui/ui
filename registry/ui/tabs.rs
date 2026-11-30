use std::rc::Rc;

use gpui::{div, prelude::*, px, App, ElementId, FontWeight, SharedString, Window};

use crate::theme::ActiveTheme;

type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// A segmented tab list. The parent view owns `selected` and renders the active panel.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    labels: Vec<SharedString>,
    selected: usize,
    on_select: Option<SelectHandler>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>, selected: usize) -> Self {
        Self {
            id: id.into(),
            labels: Vec::new(),
            selected,
            on_select: None,
        }
    }

    pub fn tab(mut self, label: impl Into<SharedString>) -> Self {
        self.labels.push(label.into());
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (active_bg, active_fg, idle_fg) =
            (theme.background, theme.foreground, theme.muted_foreground);

        div()
            .id(self.id)
            .flex()
            .items_center()
            .h(px(36.0))
            .p(px(3.0))
            .gap(px(2.0))
            .rounded(theme.radius)
            .bg(theme.muted)
            .children(self.labels.into_iter().enumerate().map(|(ix, label)| {
                let active = ix == self.selected;
                let handler = self.on_select.clone();
                div()
                    .id(ix)
                    .flex()
                    .items_center()
                    .h_full()
                    .px(px(12.0))
                    .rounded(px(6.0))
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .text_color(if active { active_fg } else { idle_fg })
                    .when(active, |this| this.bg(active_bg).shadow_sm())
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, window, cx| handler(&ix, window, cx))
                    })
                    .child(label)
            }))
    }
}
