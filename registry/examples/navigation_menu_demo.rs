use gpui::{div, prelude::*, px, Context, Window};

use crate::icons::{CIRCLE_ALERT, CIRCLE_CHECK, CIRCLE_DASHED};
use crate::ui::navigation_menu::{NavigationMenu, NavigationMenuItem, NavigationMenuLink};

const GETTING_STARTED: [(&str, &str); 3] = [
    ("Introduction", "Re-usable components built with Tailwind CSS."),
    ("Installation", "How to install dependencies and structure your app."),
    ("Typography", "Styles for headings, paragraphs, lists...etc"),
];

const COMPONENTS: [(&str, &str); 6] = [
    (
        "Alert Dialog",
        "A modal dialog that interrupts the user with important content and expects a response.",
    ),
    ("Hover Card", "For sighted users to preview content available behind a link."),
    (
        "Progress",
        "Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.",
    ),
    ("Scroll-area", "Visually or semantically separates content."),
    (
        "Tabs",
        "A set of layered sections of content—known as tab panels—that are displayed one at a time.",
    ),
    (
        "Tooltip",
        "A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.",
    ),
];

#[derive(Default)]
pub struct NavigationMenuDemo {
    open: Option<usize>,
}

impl Render for NavigationMenuDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let getting_started = div().flex().flex_col().children(
            GETTING_STARTED
                .iter()
                .enumerate()
                .map(|(ix, (title, description))| NavigationMenuLink::new(("start", ix), *title).description(*description)),
        );

        // shadcn's `grid gap-2 md:grid-cols-2`, `md:w-[500px] lg:w-[600px]`.
        let components_width = if window.viewport_size().width >= px(1024.0) { px(600.0) } else { px(500.0) };
        let components = div().flex().flex_col().gap_2().children(COMPONENTS.chunks(2).enumerate().map(|(row, pair)| {
            div().flex().gap_2().children(pair.iter().enumerate().map(move |(col, (title, description))| {
                div()
                    .flex_1()
                    .min_w_0()
                    .child(NavigationMenuLink::new(("component", row * 2 + col), *title).description(*description))
            }))
        }));

        let with_icon = div()
            .flex()
            .flex_col()
            .child(NavigationMenuLink::new("backlog", "Backlog").icon(CIRCLE_ALERT))
            .child(NavigationMenuLink::new("todo", "To Do").icon(CIRCLE_DASHED))
            .child(NavigationMenuLink::new("done", "Done").icon(CIRCLE_CHECK));

        // Top-aligned so the panels have room to open downward in the preview.
        div().h(px(320.0)).flex().items_start().child(
            NavigationMenu::new("navigation-menu-demo", self.open)
                .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(NavigationMenuItem::new("Getting started").width(px(384.0)).content(getting_started))
                .item(NavigationMenuItem::new("Components").width(components_width).content(components))
                .item(NavigationMenuItem::new("With Icon").width(px(200.0)).content(with_icon))
                .item(NavigationMenuItem::new("Docs")),
        )
    }
}
