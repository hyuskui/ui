use std::sync::Arc;

use gpui::{
    div, prelude::*, px, AnimationExt, AnyElement, App, Div, ElementId, Entity, FontWeight,
    Pixels, SharedString, SpringAnimation, SpringConfig, Window,
};

use crate::theme::ActiveTheme;

/// Stands in for shadcn's `transition-colors` (150ms) on the row hover: critically damped
/// (damping = 2 * sqrt(stiffness)), so the tint eases in and out without flicker.
const HOVER_SPRING: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);
/// A head cell's height (`h-10`).
const HEAD_HEIGHT: Pixels = px(40.0);
/// A cell's padding (`p-2`) and line height (`text-sm`).
const CELL_PADDING: Pixels = px(8.0);
const LINE_HEIGHT: Pixels = px(20.0);

/// A column's header and how its cells are laid out. GPUI has no table layout, so every
/// cell in a column takes the same width and alignment from here.
pub struct TableColumn {
    header: SharedString,
    width: Option<Pixels>,
    align_end: bool,
}

impl TableColumn {
    /// A column sized like an HTML table's auto column: with an id on the table, the leftover
    /// width is shared in proportion to each column's widest cell; without one, equally.
    pub fn new(header: impl Into<SharedString>) -> Self {
        Self {
            header: header.into(),
            width: None,
            align_end: false,
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Right-aligns the column, for numbers and amounts.
    pub fn align_end(mut self) -> Self {
        self.align_end = true;
        self
    }
}

/// A static data table: a header row, body rows, an optional footer row and caption.
#[derive(IntoElement)]
pub struct Table {
    id: Option<ElementId>,
    columns: Vec<TableColumn>,
    header: Option<Vec<AnyElement>>,
    /// Each row's cells and whether it is drawn selected.
    rows: Vec<(Vec<AnyElement>, bool)>,
    footer: Option<Vec<AnyElement>>,
    caption: Option<SharedString>,
}

impl Table {
    pub fn new() -> Self {
        Self {
            id: None,
            columns: Vec::new(),
            header: None,
            rows: Vec::new(),
            footer: None,
            caption: None,
        }
    }

    /// Keeps the table's state between renders: the column widths measured from the cells,
    /// and each row's hover tint, which fades like shadcn's `transition-colors`. It must be
    /// unique among the tables on screen. Without one, auto columns share the width equally
    /// and the tint switches at once.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }

    /// One cell per column. Extra cells are dropped; missing ones are left blank.
    pub fn row<E: IntoElement>(mut self, cells: impl IntoIterator<Item = E>) -> Self {
        self.rows.push((cells.into_iter().map(IntoElement::into_any_element).collect(), false));
        self
    }

    /// A row drawn with the muted background shadcn/ui gives selected rows.
    pub fn selected_row<E: IntoElement>(mut self, cells: impl IntoIterator<Item = E>) -> Self {
        self.rows.push((cells.into_iter().map(IntoElement::into_any_element).collect(), true));
        self
    }

    /// Header cells to show instead of the column titles, e.g. sort buttons or a select-all
    /// checkbox. Widths and alignment still come from the columns.
    pub fn header<E: IntoElement>(mut self, cells: impl IntoIterator<Item = E>) -> Self {
        self.header = Some(cells.into_iter().map(IntoElement::into_any_element).collect());
        self
    }

    /// A summary row under the body, e.g. totals. Pass `""` for cells to leave blank; text in
    /// a cell may run on into the blank cells after it, like a `colSpan`.
    pub fn footer<E: IntoElement>(mut self, cells: impl IntoIterator<Item = E>) -> Self {
        self.footer = Some(cells.into_iter().map(IntoElement::into_any_element).collect());
        self
    }

    /// A short description shown below the table.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (border, row_hover, selected_bg, fg, muted_fg) = {
            let theme = cx.theme();
            (theme.border, theme.muted.opacity(0.5), theme.muted, theme.foreground, theme.muted_foreground)
        };
        let columns = self.columns;
        let id = self.id;
        let child_id = |id: &ElementId, name: String| ElementId::NamedChild(Arc::new(id.clone()), name.into());

        // Each auto column's widest cell, padding included, measured from the last frame.
        let widths: Option<Entity<Vec<f32>>> = id
            .as_ref()
            .map(|id| window.use_keyed_state(child_id(id, "column-widths".into()), cx, |_, _| Vec::new()));
        // This frame's measurements, gathered fresh so columns can also shrink when the rows change
        // (paging, filtering); they replace `widths` once every cell has been measured.
        let next: Option<Entity<Vec<f32>>> = id
            .as_ref()
            .map(|id| window.use_keyed_state(child_id(id, "column-widths-next".into()), cx, |_, _| Vec::new()));
        let measured = widths.as_ref().map(|widths| widths.read(cx).clone()).unwrap_or_default();
        let all_measured = columns
            .iter()
            .enumerate()
            .all(|(ix, column)| column.width.is_some() || measured.get(ix).is_some_and(|w| *w > 0.0));

        let cell = |ix: usize, content: Option<AnyElement>, measure: bool| -> Div {
            let column = columns.get(ix);
            let cell = div()
                .flex()
                .items_center()
                .min_w_0()
                .px(CELL_PADDING)
                .map(|mut this| match column.and_then(|c| c.width) {
                    Some(width) => this.flex_none().w(width),
                    None => {
                        // Like an HTML table's auto layout: the room left after the fixed
                        // columns is shared in proportion to each column's widest cell.
                        // Starting each column at its widest cell and growing it by that same
                        // weight gives every column `total * widest / sum of widest`.
                        match measured.get(ix).copied().filter(|_| all_measured) {
                            Some(widest) => {
                                this.style().flex_grow = Some(widest);
                                this.flex_basis(px(widest))
                            }
                            None => {
                                this.style().flex_grow = Some(1.0);
                                this.flex_basis(px(0.0))
                            }
                        }
                    }
                })
                .when(column.is_some_and(|c| c.align_end), |this| this.justify_end())
                .child(div().flex_none().whitespace_nowrap().children(content));
            match (&next, measure && column.is_some_and(|c| c.width.is_none())) {
                (Some(next), true) => {
                    let next = next.clone();
                    cell.on_children_prepainted(move |bounds, _, cx| {
                        let Some(content) = bounds.first() else { return };
                        let needed = f32::from(content.size.width) + 2.0 * f32::from(CELL_PADDING);
                        next.update(cx, |next, _| {
                            if next.len() <= ix {
                                next.resize(ix + 1, 0.0);
                            }
                            next[ix] = next[ix].max(needed);
                        });
                    })
                }
                _ => cell,
            }
        };
        let line = |cells: Vec<AnyElement>, measure: bool| {
            let mut cells = cells.into_iter();
            div().flex().children((0..columns.len()).map(|ix| cell(ix, cells.next(), measure)))
        };

        let header = match self.header {
            Some(cells) => line(cells, true),
            None => line(
                columns.iter().map(|column| column.header.clone().into_any_element()).collect(),
                true,
            ),
        }
        .h(HEAD_HEIGHT)
        .border_b_1()
        .border_color(border)
        .font_weight(FontWeight::MEDIUM);

        // Rows are as tall as their content plus `p-2`, with a rule under each but the last.
        let last = self.rows.len().saturating_sub(1);
        let rows: Vec<AnyElement> = self
            .rows
            .into_iter()
            .enumerate()
            .map(|(ix, (cells, selected))| {
                let row = line(cells, true)
                    .py(CELL_PADDING)
                    .min_h(LINE_HEIGHT + CELL_PADDING * 2.0)
                    .when(ix != last, |this| this.border_b_1().border_color(border));
                // Selected rows keep their fill; hovering them doesn't change it.
                if selected {
                    return row.bg(selected_bg).into_any_element();
                }
                let Some(id) = &id else {
                    return row.hover(move |style| style.bg(row_hover)).into_any_element();
                };
                let hovered =
                    window.use_keyed_state(child_id(id, format!("row-hovered-{ix}")), cx, |_, _| false);
                let is_hovered = *hovered.read(cx);
                row.id(child_id(id, format!("row-{ix}")))
                    .on_hover(move |over, _, cx| {
                        hovered.update(cx, |hovered, cx| {
                            *hovered = *over;
                            cx.notify();
                        })
                    })
                    .with_spring(
                        child_id(id, format!("row-tint-{ix}")),
                        SpringAnimation::new(HOVER_SPRING).to(is_hovered),
                        move |this, phase| {
                            this.bg(row_hover.opacity(phase.interpolate_clamped(0.0, 1.0)))
                        },
                    )
                    .into_any_element()
            })
            .collect();

        // `bg-muted/50 border-t font-medium`. Footer cells size their columns too, as single
        // table cells would.
        let footer = self.footer.map(|cells| {
            line(cells, true)
                .h(px(36.5))
                .border_t_1()
                .border_color(border)
                .bg(row_hover)
                .font_weight(FontWeight::MEDIUM)
        });

        let settle = widths.clone().zip(next.clone());
        div()
            .w_full()
            .flex()
            .flex_col()
            // Runs after every cell has measured itself: adopt this frame's widths if they differ
            // from the ones laid out, then start the next frame's measurements from scratch.
            .when_some(settle, |this, (widths, next)| {
                this.on_children_prepainted(move |_, window, cx| {
                    let fresh = next.update(cx, |next, _| std::mem::take(next));
                    let changed = widths.update(cx, |widths, _| {
                        let differs = fresh.len() != widths.len()
                            || fresh.iter().zip(widths.iter()).any(|(a, b)| (a - b).abs() > 0.5);
                        if differs {
                            *widths = fresh;
                        }
                        differs
                    });
                    if changed {
                        window.request_animation_frame();
                    }
                })
            })
            .text_sm()
            .line_height(LINE_HEIGHT)
            .text_color(fg)
            .child(header)
            .children(rows)
            .children(footer)
            .when_some(self.caption, |this, caption| {
                this.child(div().mt_4().text_center().text_color(muted_fg).child(caption))
            })
    }
}
