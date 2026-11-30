use std::rc::Rc;

use gpui::{
    canvas, div, point, prelude::*, px, AnyElement, App, ElementId, Hsla, PathBuilder, SharedString,
    Window,
};

use crate::theme::ActiveTheme;

type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;
type SeparatorFactory = Box<dyn Fn() -> AnyElement + 'static>;

const ELLIPSIS_GROUP: &str = "breadcrumb-ellipsis";

enum Crumb {
    Link(SharedString),
    Ellipsis,
    Element(AnyElement),
}

/// A trail of links to the current page. The last item is the current page and is not
/// clickable; clicking any other link calls `on_select` with its index.
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    crumbs: Vec<Crumb>,
    on_select: Option<SelectHandler>,
    separator: Option<SeparatorFactory>,
}

impl Breadcrumb {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            crumbs: Vec::new(),
            on_select: None,
            separator: None,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.crumbs.push(Crumb::Link(label.into()));
        self
    }

    /// Stands in for collapsed levels of a deep trail. It takes an index like a link does.
    pub fn ellipsis(mut self) -> Self {
        self.crumbs.push(Crumb::Ellipsis);
        self
    }

    /// Any element as a crumb, such as a dropdown menu trigger. It takes an index like a link
    /// does, but handles its own clicks: `on_select` is not called for it.
    pub fn element(mut self, element: impl IntoElement) -> Self {
        self.crumbs.push(Crumb::Element(element.into_any_element()));
        self
    }

    /// Replaces the chevron between crumbs. The closure is called once per separator.
    pub fn separator<E: IntoElement>(mut self, separator: impl Fn() -> E + 'static) -> Self {
        self.separator = Some(Box::new(move || separator().into_any_element()));
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, muted) = (theme.foreground, theme.muted_foreground);
        let last = self.crumbs.len().saturating_sub(1);

        let mut row = div()
            .id(self.id)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(10.0))
            .text_sm()
            .text_color(muted);

        for (ix, crumb) in self.crumbs.into_iter().enumerate() {
            if ix > 0 {
                row = match &self.separator {
                    Some(separator) => row.child(separator()),
                    None => row.child(chevron_right(muted)),
                };
            }
            let current = ix == last;
            let handler = self.on_select.clone().filter(|_| !current);
            let item = move || {
                div()
                    .id(ix)
                    .flex()
                    .items_center()
                    .when(!current, |this| {
                        this.cursor_pointer().hover(move |style| style.text_color(fg))
                    })
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, window, cx| handler(&ix, window, cx))
                    })
            };
            row = row.child(match crumb {
                Crumb::Link(label) => item()
                    .when(current, |this| this.text_color(fg))
                    .child(label)
                    .into_any_element(),
                Crumb::Ellipsis => item()
                    .group(ELLIPSIS_GROUP)
                    .size(px(20.0))
                    .justify_center()
                    .child(dots(muted, fg))
                    .into_any_element(),
                Crumb::Element(element) => element,
            });
        }
        row
    }
}

/// Three dots built from divs, so it renders the same in any font. Text color does not reach
/// fills, so the dots follow the item's hover through a group instead.
fn dots(color: Hsla, hover: Hsla) -> impl IntoElement {
    div().flex().gap(px(3.0)).children((0..3).map(move |_| {
        div()
            .size(px(3.0))
            .rounded_full()
            .bg(color)
            .group_hover(ELLIPSIS_GROUP, move |style| style.bg(hover))
    }))
}

/// Lucide's chevron-right, drawn as a path because the preview fonts carry no icon glyphs.
fn chevron_right(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let unit = bounds.size.width / 24.0;
            let at = |x: f32, y: f32| point(origin.x + unit * x, origin.y + unit * y);
            let mut path = PathBuilder::stroke(unit * 2.0);
            path.move_to(at(9.0, 6.0));
            path.line_to(at(15.0, 12.0));
            path.line_to(at(9.0, 18.0));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .flex_none()
    .size(px(14.0))
}
