//! A data table with sortable columns, a text filter, row selection and pagination, built on
//! `Table`. It is generic over your row type: each `DataColumn` says how to draw a cell and,
//! optionally, how to compare two rows.

use std::{cmp::Ordering, collections::BTreeSet, rc::Rc};

use gpui::{div, prelude::*, px, AnyElement, App, ElementId, Entity, Pixels, SharedString, Window};

use crate::icons::{icon, ARROW_UP_DOWN, CHEVRON_DOWN};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::checkbox::Checkbox;
use crate::ui::dropdown_menu::{DropdownMenu, MenuItem};
use crate::ui::input::TextInput;
use crate::ui::popover::Align;
use crate::ui::table::{Table, TableColumn};

/// The checkbox column: the 16px box after the cell's 8px left padding, with no right padding
/// (`[&:has([role=checkbox])]:pr-0`), plus the share of the spare width shadcn's table gives it.
const SELECT_COLUMN_WIDTH: Pixels = px(33.0);
/// `max-w-sm` for the filter input.
const FILTER_WIDTH: Pixels = px(384.0);
/// `w-44` for the Columns menu.
const COLUMNS_MENU_WIDTH: Pixels = px(176.0);

type ChangeHandler = Rc<dyn Fn(&DataTableState, &mut Window, &mut App) + 'static>;
type Compare<R> = Rc<dyn Fn(&R, &R) -> Ordering + 'static>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// Everything about the table the user can change, except the filter text, which lives in the
/// filter's `TextInput`. Keep one in your view and replace it in `on_change`.
#[derive(Clone, Debug, PartialEq)]
pub struct DataTableState {
    /// The id of the column rows are sorted by, and in which direction.
    pub sort: Option<(SharedString, SortDirection)>,
    /// The `row_key` of every selected row, including rows on other pages or filtered out.
    pub selected: BTreeSet<SharedString>,
    /// The current page, from 1. Clamped to the pages that exist when drawn.
    pub page: usize,
    /// The ids of the columns hidden from the Columns menu.
    pub hidden: BTreeSet<SharedString>,
    /// Whether the Columns menu is open.
    pub columns_menu_open: bool,
}

impl Default for DataTableState {
    fn default() -> Self {
        Self {
            sort: None,
            selected: BTreeSet::new(),
            page: 1,
            hidden: BTreeSet::new(),
            columns_menu_open: false,
        }
    }
}

/// How one column of `R` is drawn and sorted.
pub struct DataColumn<R> {
    id: SharedString,
    header: SharedString,
    width: Option<Pixels>,
    align_end: bool,
    cell: Box<dyn Fn(&R) -> AnyElement + 'static>,
    compare: Option<Compare<R>>,
    hideable: bool,
}

impl<R: 'static> DataColumn<R> {
    /// `id` names the column in `DataTableState::sort`; `cell` draws its value for one row.
    pub fn new<E: IntoElement>(
        id: impl Into<SharedString>,
        header: impl Into<SharedString>,
        cell: impl Fn(&R) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            width: None,
            align_end: false,
            cell: Box::new(move |row| cell(row).into_any_element()),
            compare: None,
            hideable: true,
        }
    }

    /// Whether the Columns menu lists the column, so it can be hidden. On by default; turn
    /// it off for columns such as row actions.
    pub fn hideable(mut self, hideable: bool) -> Self {
        self.hideable = hideable;
        self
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

    /// Makes the header a sort button that orders rows with `compare`.
    pub fn sort_by(mut self, compare: impl Fn(&R, &R) -> Ordering + 'static) -> Self {
        self.compare = Some(Rc::new(compare));
        self
    }

    /// Makes the header a sort button that orders rows by `key`.
    pub fn sort_by_key<K: Ord>(self, key: impl Fn(&R) -> K + 'static) -> Self {
        self.sort_by(move |a, b| key(a).cmp(&key(b)))
    }
}

/// A controlled data table: the parent view owns a `DataTableState` and replaces it in
/// `on_change`, and owns the filter's `TextInput` entity.
#[derive(IntoElement)]
pub struct DataTable<R: 'static> {
    id: ElementId,
    rows: Vec<R>,
    columns: Vec<DataColumn<R>>,
    row_key: Box<dyn Fn(&R) -> SharedString + 'static>,
    state: DataTableState,
    on_change: Option<ChangeHandler>,
    filter: Option<(Entity<TextInput>, Box<dyn Fn(&R, &str) -> bool + 'static>)>,
    selectable: bool,
    column_menu: bool,
    page_size: usize,
    empty: SharedString,
}

impl<R: 'static> DataTable<R> {
    /// `row_key` gives each row a stable identity, so selection survives sorting, filtering and
    /// paging.
    pub fn new(
        id: impl Into<ElementId>,
        rows: impl IntoIterator<Item = R>,
        row_key: impl Fn(&R) -> SharedString + 'static,
        state: DataTableState,
    ) -> Self {
        Self {
            id: id.into(),
            rows: rows.into_iter().collect(),
            columns: Vec::new(),
            row_key: Box::new(row_key),
            state,
            on_change: None,
            filter: None,
            selectable: false,
            column_menu: false,
            page_size: 10,
            empty: "No results.".into(),
        }
    }

    pub fn column(mut self, column: DataColumn<R>) -> Self {
        self.columns.push(column);
        self
    }

    /// Shows `input` above the table and keeps the rows for which `matches(row, text)` holds.
    /// Create the input with `window.use_keyed_state`, or with `cx.new` plus a subscription to
    /// `InputEvent::Change` that calls `cx.notify()`, so your view redraws as the user types.
    pub fn filter(mut self, input: Entity<TextInput>, matches: impl Fn(&R, &str) -> bool + 'static) -> Self {
        self.filter = Some((input, Box::new(matches)));
        self
    }

    /// Adds a checkbox column. The header checkbox selects or clears the current page.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Adds a Columns menu beside the filter, with a checkbox to show or hide each hideable
    /// column.
    pub fn column_menu(mut self, column_menu: bool) -> Self {
        self.column_menu = column_menu;
        self
    }

    /// Rows per page. 10 by default.
    pub fn page_size(mut self, page_size: usize) -> Self {
        self.page_size = page_size.max(1);
        self
    }

    /// Text shown when no row matches the filter. "No results." by default.
    pub fn empty(mut self, empty: impl Into<SharedString>) -> Self {
        self.empty = empty.into();
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&DataTableState, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl<R: 'static> RenderOnce for DataTable<R> {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (foreground, muted_foreground) = (theme.foreground, theme.muted_foreground);
        let state = self.state;
        let handler = self.on_change;
        // Every control hands the parent a copy of the state with one change applied.
        let emit = {
            let state = state.clone();
            move |change: Box<dyn Fn(&mut DataTableState)>| {
                let (state, handler) = (state.clone(), handler.clone());
                move |window: &mut Window, cx: &mut App| {
                    if let Some(handler) = &handler {
                        let mut next = state.clone();
                        change(&mut next);
                        handler(&next, window, cx);
                    }
                }
            }
        };

        let query = self
            .filter
            .as_ref()
            .map(|(input, _)| input.read(cx).text())
            .unwrap_or_default();
        let mut visible: Vec<&R> = match &self.filter {
            Some((_, matches)) if !query.trim().is_empty() => self
                .rows
                .iter()
                .filter(|row| matches(row, query.trim()))
                .collect(),
            _ => self.rows.iter().collect(),
        };
        let sort = state.sort.as_ref().and_then(|(id, direction)| {
            let column = self.columns.iter().find(|column| &column.id == id)?;
            Some((column.compare.clone()?, *direction))
        });
        if let Some((compare, direction)) = sort {
            visible.sort_by(|a, b| match direction {
                SortDirection::Ascending => compare(a, b),
                SortDirection::Descending => compare(b, a),
            });
        }

        let filtered = visible.len();
        let total_pages = filtered.div_ceil(self.page_size).max(1);
        let page = state.page.clamp(1, total_pages);
        let page_rows: Vec<&R> = visible
            .iter()
            .skip((page - 1) * self.page_size)
            .take(self.page_size)
            .copied()
            .collect();
        let page_keys: Vec<SharedString> = page_rows.iter().map(|row| (self.row_key)(row)).collect();
        let selected_count = visible
            .iter()
            .filter(|row| state.selected.contains(&(self.row_key)(row)))
            .count();

        // Hidden columns drop out of the table but stay in the Columns menu.
        let (shown, all_columns): (Vec<&DataColumn<R>>, &Vec<DataColumn<R>>) = (
            self.columns.iter().filter(|column| !state.hidden.contains(&column.id)).collect(),
            &self.columns,
        );

        let mut table = Table::new().id(ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "table".into()));
        let mut header: Vec<AnyElement> = Vec::new();
        if self.selectable {
            table = table.column(TableColumn::new("").width(SELECT_COLUMN_WIDTH));
            let all = !page_keys.is_empty() && page_keys.iter().all(|key| state.selected.contains(key));
            let keys = page_keys.clone();
            let toggle = emit(Box::new(move |state| {
                for key in &keys {
                    if all {
                        state.selected.remove(key);
                    } else {
                        state.selected.insert(key.clone());
                    }
                }
            }));
            header.push(
                Checkbox::new("select-all", all)
                    .disabled(page_keys.is_empty())
                    .on_toggle(move |_, window, cx| toggle(window, cx))
                    .into_any_element(),
            );
        }
        for column in &shown {
            let mut table_column = TableColumn::new(column.header.clone());
            if let Some(width) = column.width {
                table_column = table_column.width(width);
            }
            if column.align_end {
                table_column = table_column.align_end();
            }
            table = table.column(table_column);

            if column.compare.is_none() {
                header.push(column.header.clone().into_any_element());
                continue;
            }
            let direction = state
                .sort
                .as_ref()
                .filter(|(id, _)| id == &column.id)
                .map(|(_, direction)| *direction);
            let id = column.id.clone();
            // A second click flips the order; sorting starts over on the first page.
            let toggle = emit(Box::new(move |state| {
                let next = match direction {
                    Some(SortDirection::Ascending) => SortDirection::Descending,
                    _ => SortDirection::Ascending,
                };
                state.sort = Some((id.clone(), next));
                state.page = 1;
            }));
            // shadcn's header is a default-size ghost button with an up-down arrow, whatever
            // the order.
            header.push(
                Button::new(ElementId::Name(format!("sort-{}", column.id).into()), column.header.clone())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Md)
                    .trailing(icon(ARROW_UP_DOWN).text_color(foreground))
                    .on_click(move |_, window, cx| toggle(window, cx))
                    .into_any_element(),
            );
        }
        table = table.header(header);

        for (row, key) in page_rows.iter().zip(&page_keys) {
            let selected = state.selected.contains(key);
            let mut cells: Vec<AnyElement> = Vec::new();
            if self.selectable {
                let id = ElementId::Name(format!("select-{key}").into());
                let key = key.clone();
                let toggle = emit(Box::new(move |state| {
                    if !state.selected.remove(&key) {
                        state.selected.insert(key.clone());
                    }
                }));
                cells.push(
                    Checkbox::new(id, selected)
                        .on_toggle(move |_, window, cx| toggle(window, cx))
                        .into_any_element(),
                );
            }
            cells.extend(shown.iter().map(|column| (column.cell)(row)));
            table = if selected {
                table.selected_row(cells)
            } else {
                table.row(cells)
            };
        }

        // `h-24 text-center` across every column.
        let empty = (filtered == 0).then(|| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(96.0))
                .text_sm()
                .text_color(foreground)
                .child(self.empty.clone())
        });

        let columns_menu = self.column_menu.then(|| {
            let open = emit(Box::new(|state| state.columns_menu_open = !state.columns_menu_open));
            let trigger = Button::new("columns", "Columns")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Md)
                .trailing(icon(CHEVRON_DOWN).text_color(foreground));
            all_columns.iter().filter(|column| column.hideable).fold(
                DropdownMenu::new("columns-menu", state.columns_menu_open)
                    .trigger(trigger)
                    .align(Align::End)
                    .width(COLUMNS_MENU_WIDTH)
                    .on_open_change(move |_, window, cx| open(window, cx)),
                |menu, column| {
                    let id = column.id.clone();
                    let toggle = emit(Box::new(move |state| {
                        if !state.hidden.remove(&id) {
                            state.hidden.insert(id.clone());
                        }
                    }));
                    // The menu lists column ids, capitalized like shadcn's `capitalize`.
                    let mut label = column.id.to_string();
                    if let Some(first) = label.get(..1) {
                        label = first.to_uppercase() + &label[1..];
                    }
                    menu.item(
                        MenuItem::new(label)
                            .checked(!state.hidden.contains(&column.id))
                            .close_on_select(false)
                            .on_select(move |_, window, cx| toggle(window, cx)),
                    )
                },
            )
        });

        let toolbar = (self.filter.is_some() || columns_menu.is_some()).then(|| {
            div()
                .flex()
                .items_center()
                .py_4()
                .when_some(self.filter.as_ref().map(|(input, _)| input.clone()), |this, input| {
                    this.child(div().w(FILTER_WIDTH).max_w_full().child(input))
                })
                .when_some(columns_menu, |this, menu| this.child(div().ml_auto().child(menu)))
        });

        let previous = emit(Box::new(move |state| state.page = page - 1));
        let next = emit(Box::new(move |state| state.page = page + 1));
        let footer = div()
            .flex()
            .items_center()
            .justify_end()
            .gap_2()
            .py_4()
            .child(
                div()
                    .flex_1()
                    .text_sm()
                    .line_height(px(20.0))
                    .text_color(muted_foreground)
                    .when(self.selectable, |this| {
                        this.child(format!("{selected_count} of {filtered} row(s) selected."))
                    }),
            )
            .child(
                Button::new("previous", "Previous")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .disabled(page <= 1)
                    .on_click(move |_, window, cx| previous(window, cx)),
            )
            .child(
                Button::new("next", "Next")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .disabled(page >= total_pages)
                    .on_click(move |_, window, cx| next(window, cx)),
            );

        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .children(toolbar)
            .child(
                // `rounded-md border`.
                div()
                    .rounded(theme.radius - px(2.0))
                    .border_1()
                    .border_color(theme.border)
                    .overflow_hidden()
                    .child(table)
                    .children(empty),
            )
            .child(footer)
    }
}
