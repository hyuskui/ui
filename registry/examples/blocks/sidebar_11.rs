//! sidebar-11
//!
//! A sidebar with a collapsible file tree
//! @order 11

use std::collections::HashSet;
use std::f32::consts::FRAC_PI_2;

use gpui::{div, prelude::*, px, radians, svg, AnyElement, App, Context, Div, FontWeight, SharedString, Transformation, Window};

use crate::theme::ActiveTheme;
use crate::ui::breadcrumb::Breadcrumb;
use crate::ui::separator::Separator;
use crate::ui::sidebar::{SidebarStyle, Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenuButton, SidebarTrigger};
use crate::icons::{CHEVRON_RIGHT, FILE, FOLDER};

enum Node {
    File(&'static str),
    Folder(&'static str, &'static [Node]),
}

const TREE: &[Node] = &[
    Node::Folder(
        "app",
        &[
            Node::Folder("api", &[Node::Folder("hello", &[Node::File("route.ts")])]),
            Node::File("page.tsx"),
            Node::File("layout.tsx"),
            Node::Folder("blog", &[Node::File("page.tsx")]),
        ],
    ),
    Node::Folder(
        "components",
        &[Node::Folder("ui", &[Node::File("button.tsx"), Node::File("card.tsx")]), Node::File("header.tsx"), Node::File("footer.tsx")],
    ),
    Node::Folder("lib", &[Node::File("util.ts")]),
    Node::Folder("public", &[Node::File("favicon.ico"), Node::File("vercel.svg")]),
    Node::File(".eslintrc.json"),
    Node::File(".gitignore"),
    Node::File("next.config.js"),
    Node::File("tailwind.config.js"),
    Node::File("package.json"),
    Node::File("README.md"),
];

/// Files changed since the last commit, with their git status.
const CHANGES: [(&str, &str); 3] = [("README.md", "M"), ("api/hello/route.ts", "U"), ("app/layout.tsx", "M")];

pub struct Sidebar11 {
    collapsed: bool,
    open: HashSet<String>,
    selected: String,
}

impl Default for Sidebar11 {
    fn default() -> Self {
        Self {
            collapsed: false,
            open: ["components", "components/ui"].into_iter().map(String::from).collect(),
            selected: "components/ui/button.tsx".into(),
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
            let click_path = path.clone();
            let fg = theme.foreground;
            // shadcn's tree rows are menu buttons: 32px, a chevron that turns for folders, then
            // the folder or file icon. The selected file is only bolder.
            let row = div()
                .id(SharedString::from(path.clone()))
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .h(px(32.0))
                .p_2()
                .rounded(theme.radius - px(2.0))
                .text_sm()
                .cursor_pointer()
                .when(selected, |this| this.font_weight(FontWeight::MEDIUM))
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
                .when(children.is_some(), |this| {
                    this.child(svg().data(CHEVRON_RIGHT).flex_none().size(px(16.0)).text_color(fg).when(open, |this| {
                        this.with_transformation(Transformation::rotate(radians(FRAC_PI_2)))
                    }))
                })
                .child(svg().data(if children.is_some() { FOLDER } else { FILE }).flex_none().size(px(16.0)).text_color(fg))
                .child(div().truncate().child(name.to_string()));
            let mut item = div().flex().flex_col().child(row);
            if let (Some(children), true) = (children, open) {
                item = item.child(
                    // shadcn's SidebarMenuSub: `mx-3.5 translate-x-px px-2.5 py-0.5 gap-1`, on a
                    // guide line.
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .ml(px(15.0))
                        .mr(px(13.0))
                        .px(px(10.0))
                        .py(px(2.0))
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
        // The tree is a SidebarMenu, so its rows follow the new-york style's 4px gap.
        let files = SidebarGroup::new().label("Files").child(div().flex().flex_col().gap_1().children(self.tree(TREE, "", cx)));
        let sidebar = Sidebar::new("sidebar", self.collapsed).style(SidebarStyle::NewYork)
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

/// The page beside the sidebar: a bordered header with the sidebar toggle and the selected
/// file's path as a breadcrumb, over placeholder content.
fn page(trigger: impl IntoElement, trail: &[&str], cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, border, radius) = (theme.muted, theme.border, theme.radius);
    let tile = move || div().rounded(radius + px(4.0)).bg(muted.opacity(0.5));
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
                .child(div().ml(px(-4.0)).child(trigger))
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
                .child(div().flex().gap_4().children((0..3).map(move |_| div().flex_1().child(tile().w_full().aspect_ratio(16.0 / 9.0)))))
                .child(tile().flex_1()),
        )
}
