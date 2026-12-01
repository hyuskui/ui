//! File Tree
//!
//! Nested collapsibles make a file explorer. Each folder is its own section, and the view keeps
//! the set of open folders.
//! @order 3
//! @height 576

use std::collections::HashSet;
use std::f32::consts::FRAC_PI_2;

use gpui::{div, prelude::*, px, radians, AnyElement, FontWeight, Transformation, Window};

use crate::icons::{icon, CHEVRON_RIGHT, FILE, FOLDER};
use crate::theme::ActiveTheme;
use crate::ui::card::{Card, CardSize};
use crate::ui::collapsible::Collapsible;
use crate::ui::tabs::Tabs;

enum Node {
    Folder(&'static str, &'static [Node]),
    File(&'static str),
}

const TREE: &[Node] = &[
    Node::Folder(
        "components",
        &[
            Node::Folder(
                "ui",
                &[
                    Node::File("button.tsx"),
                    Node::File("card.tsx"),
                    Node::File("dialog.tsx"),
                    Node::File("input.tsx"),
                    Node::File("select.tsx"),
                    Node::File("table.tsx"),
                ],
            ),
            Node::File("login-form.tsx"),
            Node::File("register-form.tsx"),
        ],
    ),
    Node::Folder("lib", &[Node::File("utils.ts"), Node::File("cn.ts"), Node::File("api.ts")]),
    Node::Folder(
        "hooks",
        &[Node::File("use-media-query.ts"), Node::File("use-debounce.ts"), Node::File("use-local-storage.ts")],
    ),
    Node::Folder("types", &[Node::File("index.d.ts"), Node::File("api.d.ts")]),
    // shadcn lists "images" without children, so it renders as a file.
    Node::Folder("public", &[Node::File("favicon.ico"), Node::File("logo.svg"), Node::File("images")]),
    Node::File("app.tsx"),
    Node::File("layout.tsx"),
    Node::File("globals.css"),
    Node::File("package.json"),
    Node::File("tsconfig.json"),
    Node::File("README.md"),
    Node::File(".gitignore"),
];

#[derive(Default)]
pub struct CollapsibleFileTree {
    open: HashSet<&'static str>,
    tab: usize,
}

impl CollapsibleFileTree {
    fn nodes(&self, nodes: &'static [Node], cx: &mut gpui::Context<Self>) -> Vec<AnyElement> {
        nodes.iter().map(|node| self.node(node, cx)).collect()
    }

    fn node(&self, node: &'static Node, cx: &mut gpui::Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let (fg, accent, accent_fg) = (theme.foreground, theme.accent, theme.accent_foreground);
        // shadcn's sm button: 28px tall, 10px inset, 12.8px medium text, 14px icons.
        let row = |id: &'static str| {
            div()
                .id(id)
                .flex()
                .items_center()
                .w_full()
                .h(px(28.0))
                .px(px(11.0))
                .rounded(theme.radius_md())
                .text_size(px(12.8))
                .line_height(px(18.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .cursor_pointer()
        };
        match node {
            Node::Folder(name, children) => {
                let open = self.open.contains(name);
                let name = *name;
                let trigger = row(name)
                    .gap_1()
                    .hover(move |style| style.bg(accent).text_color(accent_fg))
                    .child(icon(CHEVRON_RIGHT).size(px(14.0)).text_color(fg).when(open, |this| {
                        this.with_transformation(Transformation::rotate(radians(FRAC_PI_2)))
                    }))
                    .child(icon(FOLDER).size(px(14.0)).text_color(fg))
                    .child(name);
                Collapsible::new(name, open)
                    .trigger(trigger)
                    .content(div().mt_1().ml_5().flex().flex_col().gap_1().children(self.nodes(children, cx)))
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
            // shadcn's link button: underlined on hover.
            Node::File(name) => row(name)
                .gap_2()
                .hover(|style| style.underline())
                .child(icon(FILE).size(px(14.0)).text_color(fg))
                .child(*name)
                .into_any_element(),
        }
    }
}

impl Render for CollapsibleFileTree {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let tree = self.nodes(TREE, cx);
        div().w(px(256.0)).child(
            // The small card's 12px inset, with the tabs and tree 8px apart (`gap-2`). Card
            // puts its children in one block, so the gap lives in this column.
            Card::new().size(CardSize::Sm).child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        Tabs::new("file-tree-tabs", self.tab)
                            .full_width(true)
                            .tab("Explorer")
                            .tab("Outline")
                            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                                this.tab = *ix;
                                cx.notify();
                            })),
                    )
                    .child(div().flex().flex_col().gap_1().children(tree)),
            ),
        )
    }
}
