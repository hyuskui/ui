use std::rc::Rc;

use gpui::{div, prelude::*, AnyElement, App, ElementId, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::toggle::{ToggleSize, ToggleVariant};

type ChangeHandler = Rc<dyn Fn(&Vec<usize>, &mut Window, &mut App) + 'static>;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ToggleGroupMode {
    /// At most one item is pressed. Pressing the active item clears the selection.
    #[default]
    Single,
    /// Any number of items can be pressed.
    Multiple,
}

/// A row of joined toggles. The parent view owns `selected` (item indices) and updates
/// it in `on_change`, which receives the next selection in item order.
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    mode: ToggleGroupMode,
    selected: Vec<usize>,
    variant: ToggleVariant,
    size: ToggleSize,
    disabled: bool,
    items: Vec<AnyElement>,
    on_change: Option<ChangeHandler>,
}

impl ToggleGroup {
    pub fn new(id: impl Into<ElementId>, mode: ToggleGroupMode) -> Self {
        Self {
            id: id.into(),
            mode,
            selected: Vec::new(),
            variant: ToggleVariant::default(),
            size: ToggleSize::default(),
            disabled: false,
            items: Vec::new(),
            on_change: None,
        }
    }

    pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
        self.selected = selected.into_iter().collect();
        self
    }

    pub fn item(mut self, content: impl IntoElement) -> Self {
        self.items.push(content.into_any_element());
        self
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

    pub fn on_change(
        mut self,
        handler: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let disabled = self.disabled;
        let outline = self.variant == ToggleVariant::Outline;
        let (hover_bg, hover_fg) = if outline {
            (theme.accent, theme.accent_foreground)
        } else {
            (theme.muted, theme.muted_foreground)
        };
        let radius = theme.radius;
        let last = self.items.len().saturating_sub(1);
        let mode = self.mode;
        let selected = Rc::new(self.selected);
        let height = self.size.height();
        let padding_x = self.size.padding_x();

        div()
            .id(self.id)
            .flex()
            .items_center()
            .rounded(radius)
            .when(outline, |this| this.shadow_xs())
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .children(self.items.into_iter().enumerate().map(|(ix, content)| {
                let pressed = selected.contains(&ix);
                let handler = self.on_change.clone().filter(|_| !disabled);
                let selected = selected.clone();
                div()
                    .id(ix)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h(height)
                    .min_w(height)
                    .px(padding_x)
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .when(ix == 0, |this| this.rounded_l(radius))
                    .when(ix == last, |this| this.rounded_r(radius))
                    // Only the first item draws a left edge, so neighbours share one 1px border.
                    .when(outline, |this| {
                        this.border_y_1()
                            .border_r_1()
                            .when(ix == 0, |this| this.border_l_1())
                            .border_color(theme.input)
                            // Opaque so the group's shadow doesn't show through the items.
                            .bg(theme.background)
                    })
                    .when(pressed, |this| this.bg(theme.accent).text_color(theme.accent_foreground))
                    .when(!disabled, |this| {
                        this.cursor_pointer()
                            .hover(move |style| style.bg(hover_bg).text_color(hover_fg))
                    })
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, window, cx| {
                            let next = match mode {
                                ToggleGroupMode::Single if pressed => Vec::new(),
                                ToggleGroupMode::Single => vec![ix],
                                ToggleGroupMode::Multiple => {
                                    let mut next: Vec<usize> =
                                        selected.iter().copied().filter(|&i| i != ix).collect();
                                    if !pressed {
                                        next.push(ix);
                                        next.sort_unstable();
                                    }
                                    next
                                }
                            };
                            handler(&next, window, cx);
                        })
                    })
                    .child(content)
            }))
    }
}
