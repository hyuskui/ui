//! sidebar-11
//!
//! A sidebar with a collapsible file tree
//! @order 11

use std::collections::HashSet;

use gpui::{div, prelude::*, px, svg, AnyElement, App, Context, Div, SharedString, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarTrigger};

// Lucide icons. GPUI tints SVGs with the text color, so the stroke only needs to be opaque.
const FILE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>"#;
const FOLDER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#;
const CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;

enum Node {
    File(&'static str),
    Folder(&'static str, &'static [Node]),
}

const TREE: &[Node] = &[
    Node::Folder(
        "src",
        &[
            Node::Folder("ui", &[Node::File("button.rs"), Node::File("card.rs"), Node::File("dialog.rs"), Node::File("sidebar.rs")]),
            Node::Folder("views", &[Node::File("editor.rs"), Node::File("settings.rs")]),
            Node::File("main.rs"),
            Node::File("theme.rs"),
        ],
    ),
    Node::Folder("assets", &[Node::Folder("fonts", &[Node::File("Geist.ttf")]), Node::File("logo.svg")]),
    Node::Folder("tests", &[Node::File("render.rs")]),
    Node::File(".gitignore"),
    Node::File("Cargo.toml"),
    Node::File("README.md"),
];

/// Files changed since the last commit, with their git status.
const CHANGES: [(&str, &str); 3] = [("README.md", "M"), ("src/ui/button.rs", "U"), ("src/main.rs", "M")];

pub struct Sidebar11 {
    collapsed: bool,
    open: HashSet<String>,
    selected: String,
}

impl Default for Sidebar11 {
    fn default() -> Self {
        Self {
            collapsed: false,
            open: ["src", "src/ui"].into_iter().map(String::from).collect(),
            selected: "src/ui/button.rs".into(),
        }
    }
}

impl Sidebar11 {
    /// Rows for `nodes`, folders opening into an indented guide line, as shadcn's file tree.
    fn tree(&self, nodes: &'static [Node], parent: &str, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let accent = theme.accent;
        let mut rows = Vec::new();
        for node in nodes {
            let (name, children) = match node {
                Node::File(name) => (*name, None),
                Node::Folder(name, children) => (*name, Some(*children)),
            };
            let path = if parent.is_empty() { name.to_string() } else { format!("{parent}/{name}") };
            let open = self.open.contains(&path);
            let selected = self.selected == path;
            let icon = match (children.is_some(), open) {
                (false, _) => None,
                (true, false) => Some(CHEVRON_RIGHT),
                (true, true) => Some(CHEVRON_DOWN),
            };
            let click_path = path.clone();
            let row = div()
                .id(SharedString::from(path.clone()))
                .flex()
                .items_center()
                .gap_2()
                .h(px(28.0))
                .px_2()
                .rounded(px(6.0))
                .text_sm()
                .cursor_pointer()
                .when(selected, |this| this.bg(theme.accent))
                .hover(move |style| style.bg(accent))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if children.is_some() {
                        if !this.open.remove(&click_path) {
                            this.open.insert(click_path.clone());
                        }
                    } else {
                        this.selected = click_path.clone();
                    }
                    cx.notify();
                }))
                .child(div().flex_none().size(px(16.0)).children(icon.map(|icon| svg().data(icon).size(px(16.0)).text_color(theme.muted_foreground))))
                .child(svg().data(if children.is_some() { FOLDER } else { FILE }).flex_none().size(px(16.0)).text_color(theme.foreground))
                .child(div().truncate().child(name.to_string()));
            let mut item = div().flex().flex_col().child(row);
            if let (Some(children), true) = (children, open) {
                item = item.child(
                    div()
                        .flex()
                        .flex_col()
                        .ml(px(15.0))
                        .pl(px(6.0))
                        .border_l_1()
                        .border_color(theme.border)
                        .children(self.tree(children, &path, cx)),
                );
            }
            rows.push(item.into_any_element());
        }
        rows
    }
}

impl Render for Sidebar11 {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let changes = CHANGES.iter().enumerate().fold(SidebarGroup::new().label("Changes"), |group, (ix, (path, status))| {
            group.button(SidebarMenuButton::new(("change", ix), *path).icon(FILE).badge(*status))
        });
        let files = SidebarGroup::new().label("Files").child(div().flex().flex_col().children(self.tree(TREE, "", cx)));
        let sidebar = Sidebar::new("sidebar", self.collapsed)
            .collapsible(SidebarCollapsible::Offcanvas)
            .group(changes)
            .group(files);

        let trigger = SidebarTrigger::new("toggle").on_click(cx.listener(|this, _, _, cx| {
            this.collapsed = !this.collapsed;
            cx.notify();
        }));
        let trail: Vec<&str> = self.selected.split('/').collect();
        let theme = cx.theme();
        let (bg, fg) = (theme.background, theme.foreground);
        div()
            .size_full()
            .flex()
            .bg(bg)
            .text_color(fg)
            .child(sidebar)
            .child(page(trigger, &trail, cx))
    }
}

/// The page beside the sidebar: a header with the sidebar toggle and a breadcrumb, over
/// placeholder content.
fn page(trigger: impl IntoElement, trail: &[&str], cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, border) = (theme.muted, theme.border);
    let tile = move || div().rounded(px(12.0)).bg(muted.opacity(0.5));
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .h(px(64.0))
                .px_4()
                .border_b_1()
                .border_color(border)
                .child(trigger)
                .child(div().h(px(16.0)).mr_2().child(Separator::vertical()))
                .child(trail.iter().fold(Breadcrumb::new("trail"), |crumbs, item| crumbs.item(item.to_string()))),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .child(div().flex().gap_4().children((0..3).map(move |_| tile().flex_1().h(px(180.0)))))
                .child(tile().flex_1()),
        )
}
