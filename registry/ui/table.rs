use std::sync::Arc;

use gpui::{
    div, prelude::*, px, AnimationExt, AnyElement, App, Div, ElementId, FontWeight, Pixels,
    SharedString, SpringAnimation, SpringConfig, Window,
};

use crate::theme::ActiveTheme;

/// Stands in for shadcn's `transition-colors` (150ms) on the row hover: critically damped
/// (damping = 2 * sqrt(stiffness)), so the tint eases in and out without flicker.
const HOVER_SPRING: SpringConfig = SpringConfig::new(900.0, 60.0, 1.0);

/// A column's header and how its cells are laid out. GPUI has no table layout, so every
/// cell in a column takes the same width and alignment from here.
pub struct TableColumn {
    header: SharedString,
    width: Option<Pixels>,
    align_end: bool,
}

impl TableColumn {
    /// A column that shares the leftover width with the other flexible columns.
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

    /// Fades the row hover tint in and out, like shadcn's `transition-colors`, instead of
    /// switching it. The id keeps each row's hover state between renders, so it must be unique
    /// among the tables on screen. Without one the tint switches at once.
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

    /// A summary row under the body, e.g. totals. Pass `""` for cells to leave blank.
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
        let (border, row_hover, fg, muted_fg) = {
            let theme = cx.theme();
            (theme.border, theme.muted.opacity(0.5), theme.foreground, theme.muted_foreground)
        };
        let columns = self.columns;

        let cell = |ix: usize| -> Div {
            let column = columns.get(ix);
            div()
                .flex()
                .items_center()
                .min_w_0()
                .px_2()
                .map(|this| match column.and_then(|c| c.width) {
                    Some(width) => this.flex_none().w(width),
                    None => this.flex_1().flex_basis(px(0.0)),
                })
                .when(column.is_some_and(|c| c.align_end), |this| this.justify_end())
        };
        let line = |cells: Vec<AnyElement>, height: Pixels| {
            let mut cells = cells.into_iter();
            div()
                .flex()
                .h(height)
                .children((0..columns.len()).map(|ix| cell(ix).children(cells.next())))
        };

        let header = match self.header {
            Some(cells) => line(cells, px(40.0)),
            None => line(
                columns.iter().map(|column| column.header.clone().into_any_element()).collect(),
                px(40.0),
            ),
        }
        .border_b_1()
        .border_color(border)
        .font_weight(FontWeight::MEDIUM);

        // The last body row only keeps its rule when a footer follows it.
        let last = self.rows.len().saturating_sub(1);
        let has_footer = self.footer.is_some();
        let selected_bg = theme.muted;
        let id = self.id;
        let rows: Vec<AnyElement> = self
            .rows
            .into_iter()
            .enumerate()
            .map(|(ix, (cells, selected))| {
                let row = line(cells, px(40.0))
                    .when(ix != last || has_footer, |this| this.border_b_1().border_color(border));
                // Selected rows keep their fill; hovering them doesn't change it.
                if selected {
                    return row.bg(selected_bg).into_any_element();
                }
                let Some(id) = &id else {
                    return row.hover(move |style| style.bg(row_hover)).into_any_element();
                };
                let child_id =
                    |name: String| ElementId::NamedChild(Arc::new(id.clone()), name.into());
                let hovered =
                    window.use_keyed_state(child_id(format!("row-hovered-{ix}")), cx, |_, _| false);
                let is_hovered = *hovered.read(cx);
                row.id(child_id(format!("row-{ix}")))
                    .on_hover(move |over, _, cx| {
                        hovered.update(cx, |hovered, cx| {
                            *hovered = *over;
                            cx.notify();
                        })
                    })
                    .with_spring(
                        child_id(format!("row-tint-{ix}")),
                        SpringAnimation::new(HOVER_SPRING).to(is_hovered),
                        move |this, phase| {
                            this.bg(row_hover.opacity(phase.interpolate_clamped(0.0, 1.0)))
                        },
                    )
                    .into_any_element()
            })
            .collect();

        let footer = self.footer.map(|cells| {
            line(cells, px(40.0))
                .bg(row_hover)
                .font_weight(FontWeight::MEDIUM)
        });

        div()
            .w_full()
            .flex()
            .flex_col()
            .text_sm()
            .text_color(fg)
            .child(header)
            .children(rows)
            .children(footer)
            .when_some(self.caption, |this, caption| {
                this.child(
                    div()
                        .mt_4()
                        .text_center()
                        .text_color(muted_fg)
                        .child(caption),
                )
            })
    }
}
