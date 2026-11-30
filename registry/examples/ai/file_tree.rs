//! File Tree
//!
//! The files an agent changed, as a folder tree. Each file carries its line counts and whether it
//! was modified, added or deleted; folders fold, and clicking a file selects it.
//! @height 480

use std::collections::HashSet;
use std::f32::consts::FRAC_PI_2;

use gpui::{ClickEvent, Context, FontWeight, Hsla, Transformation, Window, div, prelude::*, px, radians, rgb};

use crate::icons::{CHEVRON_RIGHT, FILE_CODE, FOLDER, FOLDER_OPEN, icon};
use crate::theme::ActiveTheme;
use crate::ui::badge::{Badge, BadgeVariant};

const MONO: &str = "Geist Mono";
const INDENT: f32 = 16.0;

#[derive(Clone, Copy, PartialEq)]
enum Change {
    Modified,
    Added,
    Deleted,
}

enum Kind {
    Folder,
    File { change: Change, added: u32, removed: u32 },
}

/// One row of the tree, listed depth-first so a folder's contents follow it.
struct Node {
    path: &'static str,
    depth: usize,
    kind: Kind,
}

const fn folder(path: &'static str, depth: usize) -> Node {
    Node {
        path,
        depth,
        kind: Kind::Folder,
    }
}

const fn file(path: &'static str, depth: usize, change: Change, added: u32, removed: u32) -> Node {
    Node {
        path,
        depth,
        kind: Kind::File { change, added, removed },
    }
}

const TREE: [Node; 12] = [
    folder("src", 0),
    folder("src/auth", 1),
    file("src/auth/middleware.rs", 2, Change::Added, 56, 0),
    file("src/auth/session.rs", 2, Change::Modified, 24, 8),
    folder("src/routes", 1),
    file("src/routes/legacy.rs", 2, Change::Deleted, 0, 41),
    file("src/routes/projects.rs", 2, Change::Modified, 12, 3),
    file("src/lib.rs", 1, Change::Modified, 2, 1),
    folder("tests", 0),
    file("tests/auth.rs", 1, Change::Added, 88, 0),
    file("Cargo.toml", 0, Change::Modified, 1, 0),
    file("README.md", 0, Change::Modified, 4, 0),
];

fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Selected until the reader picks another file.
const FIRST_SELECTED: &str = "src/auth/session.rs";

/// A changed-files tree with foldable folders and a selected file.
#[derive(Default)]
pub struct FileTreePattern {
    closed: HashSet<&'static str>,
    selected: Option<&'static str>,
}

impl Render for FileTreePattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        // The theme has no success or warning colors, so pick ones that read on its background.
        let light = theme.background.l > 0.5;
        let green: Hsla = if light { rgb(0x16a34a) } else { rgb(0x4ade80) }.into();
        let amber: Hsla = if light { rgb(0xd97706) } else { rgb(0xfbbf24) }.into();
        let red = theme.destructive;
        let muted = theme.muted_foreground;

        let (mut files, mut total_added, mut total_removed) = (0, 0, 0);
        for node in &TREE {
            if let Kind::File { added, removed, .. } = node.kind {
                files += 1;
                total_added += added;
                total_removed += removed;
            }
        }

        let selected_path = self.selected.unwrap_or(FIRST_SELECTED);
        let mut rows = Vec::new();
        // Depth of the closed folder whose contents are being skipped.
        let mut hidden_below: Option<usize> = None;
        for (ix, node) in TREE.iter().enumerate() {
            if let Some(depth) = hidden_below {
                if node.depth > depth {
                    continue;
                }
                hidden_below = None;
            }
            let path = node.path;
            let row = div()
                .id(("node", ix))
                .flex()
                .items_center()
                .gap_1p5()
                .h(px(28.0))
                .pl(px(8.0 + INDENT * node.depth as f32))
                .pr_2()
                .rounded_md()
                .cursor_pointer()
                .text_sm()
                .hover(|style| style.bg(theme.accent));

            let row = match node.kind {
                Kind::Folder => {
                    let open = !self.closed.contains(path);
                    if !open {
                        hidden_below = Some(node.depth);
                    }
                    row.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if !this.closed.remove(path) {
                            this.closed.insert(path);
                        }
                        cx.notify();
                    }))
                    .child(icon(CHEVRON_RIGHT).size(px(14.0)).text_color(muted).when(open, |this| {
                        this.with_transformation(Transformation::rotate(radians(FRAC_PI_2)))
                    }))
                    .child(icon(if open { FOLDER_OPEN } else { FOLDER }).text_color(muted))
                    .child(div().text_color(theme.foreground).child(name(path)))
                }
                Kind::File { change, added, removed } => {
                    let selected = selected_path == path;
                    let (letter, color) = match change {
                        Change::Modified => ("M", amber),
                        Change::Added => ("A", green),
                        Change::Deleted => ("D", red),
                    };
                    row.when(selected, |this| this.bg(theme.accent))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.selected = Some(path);
                            cx.notify();
                        }))
                        // Keeps file icons in line with the folder icons beside the chevrons.
                        .child(div().flex_none().w(px(14.0)))
                        .child(icon(FILE_CODE).text_color(if selected { theme.foreground } else { muted }))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_color(if change == Change::Deleted {
                                    muted
                                } else {
                                    theme.foreground
                                })
                                .when(change == Change::Deleted, |this| this.line_through())
                                .when(selected, |this| this.font_weight(FontWeight::MEDIUM))
                                .child(name(path)),
                        )
                        .child(div().flex_1())
                        .child(
                            div()
                                .flex()
                                .gap_1p5()
                                .font_family(MONO)
                                .text_xs()
                                .when(added > 0, |this| {
                                    this.child(div().text_color(green).child(format!("+{added}")))
                                })
                                .when(removed > 0, |this| {
                                    this.child(div().text_color(red).child(format!("-{removed}")))
                                }),
                        )
                        .child(
                            div()
                                .w(px(14.0))
                                .flex()
                                .justify_end()
                                .font_family(MONO)
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(color)
                                .child(letter),
                        )
                }
            };
            rows.push(row);
        }

        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .h(px(44.0))
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .child("Changes"),
            )
            .child(Badge::new(files.to_string()).variant(BadgeVariant::Secondary))
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .gap_1p5()
                    .font_family(MONO)
                    .text_xs()
                    .child(div().text_color(green).child(format!("+{total_added}")))
                    .child(div().text_color(red).child(format!("-{total_removed}"))),
            );

        let footer = div()
            .flex()
            .items_center()
            .px_3()
            .h(px(36.0))
            .border_t_1()
            .border_color(theme.border)
            .font_family(MONO)
            .text_xs()
            .text_color(muted)
            .child(selected_path);

        div()
            .w(px(420.0))
            .h(px(440.0))
            .flex()
            .flex_col()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .overflow_hidden()
            .child(header)
            .child(div().flex_1().flex().flex_col().p_1p5().children(rows))
            .child(footer)
    }
}
