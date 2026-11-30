//! File Tree
//!
//! Nested collapsibles make a file explorer. Each folder is its own section, and the view keeps
//! the set of open folders.
//! @order 4

use std::collections::HashSet;

use gpui::{div, prelude::*, px, svg, AnyElement, Context, FontWeight, Window};

use crate::theme::ActiveTheme;
use crate::ui::collapsible::Collapsible;

const CHEVRON_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const CHEVRON_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;
const FOLDER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#;
const FILE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>"#;

enum Node {
    Folder(&'static str, &'static [Node]),
    File(&'static str),
}

const TREE: &[Node] = &[
    Node::Folder(
        "components",
        &[
            Node::Folder("ui", &[Node::File("button.rs"), Node::File("card.rs")]),
            Node::File("header.rs"),
            Node::File("footer.rs"),
        ],
    ),
    Node::Folder("lib", &[Node::File("utils.rs")]),
    Node::Folder("hooks", &[Node::File("use_theme.rs")]),
    Node::Folder("types", &[Node::File("index.rs")]),
    Node::Folder("public", &[Node::File("favicon.ico")]),
    Node::File("app.rs"),
    Node::File("layout.rs"),
    Node::File("Cargo.toml"),
    Node::File("README.md"),
    Node::File(".gitignore"),
];

pub struct CollapsibleFileTree {
    open: HashSet<&'static str>,
}

// The components folder starts expanded, so `Default` is written out instead of derived.
impl Default for CollapsibleFileTree {
    fn default() -> Self {
        Self { open: HashSet::from(["components"]) }
    }
}

impl CollapsibleFileTree {
    fn nodes(&self, nodes: &'static [Node], depth: usize, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme();
        let (fg, muted, hover_bg) = (theme.foreground, theme.muted_foreground, theme.accent);
        let indent = px(8.0 + 16.0 * depth as f32);
        let icon = move |data: &'static [u8]| svg().data(data).flex_none().size(px(16.0)).text_color(muted);
        let row = move || {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .h(px(28.0))
                .pl(indent)
                .pr_2()
                .rounded(px(4.0))
                .text_sm()
                .text_color(fg)
                .hover(move |style| style.bg(hover_bg))
        };

        nodes
            .iter()
            .map(|node| match node {
                Node::File(name) => row()
                    // Lines files up with folder names, past the chevron's column.
                    .child(div().flex_none().w(px(16.0)))
                    .child(icon(FILE))
                    .child(*name)
                    .into_any_element(),
                Node::Folder(name, children) => {
                    let name: &'static str = name;
                    let open = self.open.contains(name);
                    Collapsible::new(name, open)
                        .trigger(
                            row()
                                .child(icon(if open { CHEVRON_DOWN } else { CHEVRON_RIGHT }))
                                .child(icon(FOLDER))
                                .child(name),
                        )
                        .content(div().flex().flex_col().children(self.nodes(children, depth + 1, cx)))
                        .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                            if *open {
                                this.open.insert(name);
                            } else {
                                this.open.remove(name);
                            }
                            cx.notify();
                        }))
                        .into_any_element()
                }
            })
            .collect()
    }
}

impl Render for CollapsibleFileTree {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (border, muted, background) = (theme.border, theme.muted_foreground, theme.background);
        let tab = |label: &'static str, active: bool| {
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(muted)
                .when(active, |this| this.text_color(theme.foreground))
                .child(label)
        };
        let header = div()
            .flex()
            .gap_4()
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(border)
            .child(tab("EXPLORER", true))
            .child(tab("OUTLINE", false));
        let rows = self.nodes(TREE, 0, cx);

        div()
            .w(px(260.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(border)
            .bg(background)
            .child(header)
            .child(div().flex().flex_col().p_1().children(rows))
    }
}
