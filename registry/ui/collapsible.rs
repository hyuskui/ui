use gpui::{div, prelude::*, AnyElement, App, ElementId, Window};

type OpenChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A section that shows or hides its content. The parent view owns `open` and updates it in
/// `on_open_change`. Children added with `.child(...)` stay visible; `.content(...)` is only
/// shown while open.
#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    children: Vec<AnyElement>,
    content: Vec<AnyElement>,
    on_open_change: Option<OpenChangeHandler>,
}

impl Collapsible {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            children: Vec::new(),
            content: Vec::new(),
            on_open_change: None,
        }
    }

    /// The element that toggles the section when clicked, e.g. a header row.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Shown below the always-visible children while the section is open.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content.push(content.into_any_element());
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Box::new(handler));
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Collapsible {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let handler = self.on_open_change;

        div()
            .flex()
            .flex_col()
            .when_some(self.trigger, |this, trigger| {
                this.child(
                    div()
                        .id(self.id)
                        .cursor_pointer()
                        .when_some(handler, |this, handler| {
                            this.on_click(move |_, window, cx| handler(&!open, window, cx))
                        })
                        .child(trigger),
                )
            })
            .children(self.children)
            .when(open, |this| this.children(self.content))
    }
}
