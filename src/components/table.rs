//! Table: the table from the Notra dashboard in its dualtone frame. `Table` is the plain frame
//! for a small static table; `DataTable` adds typed columns, sorting, row selection, paging, a
//! toolbar, loading and empty states, and an infinite-scroll variant.

use std::borrow::Cow;
use std::collections::HashSet;
use std::rc::Rc;

use rune::{El, GrowthSpec, Icon, LoopSpec, ScrollSpec, TxHandler, col, el, icon, row, text};
use rune_headless::table::{TableRole, aria_cell, aria_column_header, aria_row, aria_table, cycle_sort_optional};

use super::button::{Button, ButtonSize, ButtonVariant};
use super::card::{card_panel, card_shell};
use super::checkbox::Checkbox;
use super::select::{Select, SelectOption, SelectSize, SelectVariant};
use super::tooltip::Tooltip;
use crate::icons;
use crate::theme::{Theme, css, ease, medium, mix, tabular};

/// Which way a column is sorted: `Ascending` or `Descending`. It is `rune-headless`'s
/// `SortDir`, so a headless `TableState` can hold a table's sort.
pub use rune_headless::SortDir as TableSortDir;

const HEADER_HEIGHT: f32 = 36.0;
const ROW_HEIGHT: f32 = 48.0;
const CELL_PAD: f32 = 16.0;
const CHECK_COLUMN: f32 = 48.0;
/// The body card's corner inside its 1-point border.
const BODY_RADIUS: f32 = 12.0;

/// How wide a column is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TableWidth {
    /// A share of the room the fixed columns leave: `Fr(2.0)` is twice as wide as `Fr(1.0)`.
    Fr(f32),
    /// A fixed width in points.
    Px(f32),
}

fn sized(e: El, width: TableWidth) -> El {
    match width {
        TableWidth::Fr(f) => e.grow(f.max(0.01)).min_w(0.0),
        TableWidth::Px(w) => e.w(w),
    }
}

/// A cell's box: the row's height, 16 points of padding, content at the start or the end.
fn cell_box(width: TableWidth, end: bool, height: f32) -> El {
    let e = sized(row().h(height).px(CELL_PAD).center_y(), width);
    if end { e.justify_end() } else { e }
}

/// Body text for a cell: 14 point, in the text colour, cut with an ellipsis when it doesn't fit.
pub fn table_text(t: &Theme, s: impl Into<String>) -> El {
    text(s.into()).font(tabular(t.ty.sm)).color(t.c.foreground).truncate()
}

/// [`table_text`] in the muted colour, for a secondary value.
pub fn table_muted(t: &Theme, s: impl Into<String>) -> El {
    text(s.into()).font(tabular(t.ty.sm)).color(t.c.muted_foreground).truncate()
}

/// What an empty table shows: an icon tile, a title, a line of help and an optional action.
pub fn table_empty(t: &Theme, glyph: &'static Icon, title: &str, description: &str, action: Option<El>) -> El {
    let c = &t.c;
    let mut e = col()
        .key("empty")
        .items_center()
        .gap(8.0)
        .padding(24.0)
        .child(
            el().size(32.0, 32.0)
                .center()
                .radius(8.0)
                .fill(c.muted)
                .mb(8.0)
                .child(icon(glyph, 16.0).color(c.foreground))
                .a11y_hidden(),
        )
        .child(text(title.to_owned()).font(medium(t.ty.sm)).color(c.foreground))
        .child(
            text(description.to_owned())
                .font(t.ty.sm.lh(22.75))
                .color(c.muted_foreground)
                .align(rune::Align::Center)
                .wrap()
                .max_w(320.0),
        );
    if let Some(action) = action {
        e = e.child(el().mt(8.0).child(action));
    }
    e
}

/// The row a body card draws under the pointer.
fn hover_fill(t: &Theme) -> rune::Color {
    mix(t.c.panel, t.c.muted, 0.5)
}

/// One body row: its hairline, hover and rounded ends, ready for cells.
fn body_row(t: &Theme, index: usize, count: usize, height: f32) -> El {
    let last = index + 1 == count;
    let top = if index == 0 { BODY_RADIUS } else { 0.0 };
    let bottom = if last { BODY_RADIUS } else { 0.0 };
    let mut e = row()
        .w_full()
        .h(height)
        .corners([top, top, bottom, bottom])
        .hover_fill(hover_fill(t))
        // `transition-colors` on the cells: 150 ms on Tailwind's default curve.
        .hover_motion(css(150.0, ease::IN_OUT), css(150.0, ease::IN_OUT));
    if !last {
        e = e.border_sides([0.0, 0.0, 1.0, 0.0], t.c.row_border);
    }
    e
}

/// A pulsing bar that stands in for a value while rows load: Tailwind's `animate-pulse`, down to
/// half strength and back every 2 seconds.
fn skeleton_bar(t: &Theme, width: f32) -> El {
    el().w(width).h(12.0).radius(6.0).fill(t.c.muted).looping(LoopSpec::opacity(2.0, 0.0, 0.5, 1.0)).a11y_hidden()
}

/// The grey shell with its parts stacked: an optional toolbar card, the header band, the body
/// card and an optional footer band.
fn frame(t: &Theme, toolbar: Option<El>, header: El, body: El, footer: Option<El>) -> El {
    // The shell's own border plus Notra's 2-point rim.
    let mut shell = card_shell(t, col().w_full().padding(3.0));
    if let Some(toolbar) = toolbar {
        shell = shell.child(
            card_panel(t, row().key("toolbar").w_full().min_h(46.0).px(CELL_PAD + 1.0).py(8.0).center_y())
                .child(toolbar),
        );
    }
    shell = shell.child(header).child(card_panel(t, col().key("body").w_full()).child(body));
    if let Some(footer) = footer {
        shell = shell.child(footer);
    }
    shell
}

// ---------------------------------------------------------------------------------------------
// Table: the plain frame
// ---------------------------------------------------------------------------------------------

/// One column of a [`Table`]: its header text, width and alignment.
pub struct TableColumn {
    label: String,
    width: TableWidth,
    end: bool,
}

impl TableColumn {
    /// A column headed `label`, taking an equal share of the width.
    pub fn new(label: impl Into<String>) -> TableColumn {
        TableColumn { label: label.into(), width: TableWidth::Fr(1.0), end: false }
    }

    pub fn width(mut self, width: TableWidth) -> Self {
        self.width = width;
        self
    }

    /// Align the header and its cells to the trailing edge, as numbers want.
    pub fn end(mut self) -> Self {
        self.end = true;
        self
    }
}

/// A small static table in the dualtone frame: no sorting, no paging. Each row is one built
/// element per column ([`table_text`] makes the usual one).
///
/// ```
/// # use notra_ui::{Table, TableColumn, Theme, table_text};
/// # let t = Theme::notra(false);
/// let invoices = Table::new("Invoices")
///     .column(TableColumn::new("Invoice"))
///     .column(TableColumn::new("Amount").end())
///     .row([table_text(&t, "INV-1042"), table_text(&t, "$250.00")])
///     .build(&t);
/// ```
#[must_use]
pub struct Table {
    label: String,
    columns: Vec<TableColumn>,
    rows: Vec<Vec<El>>,
}

impl Table {
    /// A table named `label` for assistive technology.
    pub fn new(label: impl Into<String>) -> Table {
        Table { label: label.into(), columns: Vec::new(), rows: Vec::new() }
    }

    pub fn column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }

    /// Adds a row: one element per column, in column order.
    pub fn row(mut self, cells: impl IntoIterator<Item = El>) -> Self {
        self.rows.push(cells.into_iter().collect());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let mut header = aria_row(row().key("header").w_full().h(HEADER_HEIGHT), None, Some(1), None);
        for (i, column) in self.columns.iter().enumerate() {
            let label = text(column.label.clone()).font(medium(t.ty.sm)).color(t.c.muted_foreground).truncate();
            let cell = cell_box(column.width, column.end, HEADER_HEIGHT).child(label.a11y_hidden());
            header = header.child(aria_column_header(cell, column.label.clone(), None, Some(i + 1)));
        }
        let count = self.rows.len();
        let mut body = col().w_full();
        for (index, cells) in self.rows.into_iter().enumerate() {
            let mut r = aria_row(
                body_row(t, index, count, ROW_HEIGHT).key(format!("row-{index}")),
                None,
                Some(index + 2),
                None,
            );
            for (i, (cell, column)) in cells.into_iter().zip(&self.columns).enumerate() {
                r = r.child(aria_cell(
                    cell_box(column.width, column.end, ROW_HEIGHT).child(cell),
                    false,
                    Some(i + 1),
                    None,
                ));
            }
            body = body.child(r);
        }
        let e = frame(t, None, header, body, None);
        aria_table(e, TableRole::Table, Some(&self.label), Some(count + 1), Some(self.columns.len()))
    }
}

// ---------------------------------------------------------------------------------------------
// DataTable
// ---------------------------------------------------------------------------------------------

type Cell<R> = Rc<dyn Fn(&R, &Theme) -> El>;
type RowText<R> = Rc<dyn Fn(&R) -> String>;
type SortWire = Rc<dyn Fn(&str, Option<TableSortDir>) -> TxHandler>;
type RowCheckWire = Rc<dyn Fn(Checkbox, String, bool) -> Checkbox>;
type AllCheckWire = Box<dyn FnOnce(Checkbox, bool) -> Checkbox>;
type PageWire = Rc<dyn Fn(usize) -> TxHandler>;
type SelectWire = Box<dyn FnOnce(Select, bool) -> Select>;
type ViewportWire = Box<dyn FnOnce(El) -> El>;
type RowsWire<R> = Box<dyn FnOnce(El, usize, RowBuilder<R>) -> El>;

/// One column of a [`DataTable`] over rows of type `R`.
pub struct DataTableColumn<R> {
    id: String,
    header: String,
    width: TableWidth,
    end: bool,
    sortable: bool,
    hint: Option<String>,
    cell: Cell<R>,
}

impl<R> Clone for DataTableColumn<R> {
    fn clone(&self) -> Self {
        DataTableColumn {
            id: self.id.clone(),
            header: self.header.clone(),
            width: self.width,
            end: self.end,
            sortable: self.sortable,
            hint: self.hint.clone(),
            cell: self.cell.clone(),
        }
    }
}

impl<R: 'static> DataTableColumn<R> {
    /// A column with a stable `id` (what `on_sort` receives), its header text and a closure
    /// that builds a row's cell: a badge, a link, an icon with text.
    pub fn new(id: impl Into<String>, header: impl Into<String>, cell: impl Fn(&R, &Theme) -> El + 'static) -> Self {
        DataTableColumn {
            id: id.into(),
            header: header.into(),
            width: TableWidth::Fr(1.0),
            end: false,
            sortable: false,
            hint: None,
            cell: Rc::new(cell),
        }
    }

    /// A column of plain text read from the row.
    pub fn text(id: impl Into<String>, header: impl Into<String>, value: impl Fn(&R) -> String + 'static) -> Self {
        DataTableColumn::new(id, header, move |r: &R, t: &Theme| table_text(t, value(r)))
    }

    pub fn width(mut self, width: TableWidth) -> Self {
        self.width = width;
        self
    }

    /// Align the header and its cells to the trailing edge, as numbers want.
    pub fn end(mut self) -> Self {
        self.end = true;
        self
    }

    /// The header becomes a button that asks for a sort. The app does the sorting.
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// An info mark beside the header that explains the column in a tooltip.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

/// The paging footer of a [`DataTable`]: which page shows and what the footer offers.
#[derive(Clone, Debug)]
pub struct DataTablePagination {
    page: usize,
    page_count: Option<usize>,
    has_next: bool,
    page_size: usize,
    sizes: Vec<usize>,
    size_open: bool,
    range: Option<String>,
}

impl DataTablePagination {
    /// Page `page` (counted from 1) of `page_count`, `page_size` rows to a page. The footer
    /// offers 10, 20, 30, 40 and 50 rows.
    pub fn new(page: usize, page_count: usize, page_size: usize) -> Self {
        DataTablePagination {
            page: page.max(1),
            page_count: Some(page_count.max(1)),
            has_next: page < page_count,
            page_size,
            sizes: vec![10, 20, 30, 40, 50],
            size_open: false,
            range: None,
        }
    }

    /// For a source that only knows whether more rows exist: the footer shows "Page 3" and
    /// enables Next while `has_next`.
    pub fn cursor(page: usize, has_next: bool, page_size: usize) -> Self {
        DataTablePagination { page_count: None, has_next, ..DataTablePagination::new(page, 1, page_size) }
    }

    /// The page sizes the footer's select offers.
    pub fn sizes(mut self, sizes: impl IntoIterator<Item = usize>) -> Self {
        self.sizes = sizes.into_iter().collect();
        self
    }

    /// Whether the page-size select's list is open. The app owns this.
    pub fn size_open(mut self, open: bool) -> Self {
        self.size_open = open;
        self
    }

    /// Text such as "11-20 of 170 prompts", shown at the footer's start in place of the
    /// page-size select when the table has no `on_page_size`.
    pub fn range(mut self, range: impl Into<String>) -> Self {
        self.range = Some(range.into());
        self
    }
}

/// What the row builder needs, shared between eagerly built and virtualised rows.
struct RowBuilder<R> {
    t: Theme,
    key: String,
    columns: Rc<[DataTableColumn<R>]>,
    row_id: Option<RowText<R>>,
    selected: Option<Rc<HashSet<String>>>,
    check: Option<RowCheckWire>,
    row_label: Option<RowText<R>>,
}

impl<R> Clone for RowBuilder<R> {
    fn clone(&self) -> Self {
        RowBuilder {
            t: self.t,
            key: self.key.clone(),
            columns: self.columns.clone(),
            row_id: self.row_id.clone(),
            selected: self.selected.clone(),
            check: self.check.clone(),
            row_label: self.row_label.clone(),
        }
    }
}

impl<R> RowBuilder<R> {
    /// The row's id, or its position when the table has no `row_id`.
    fn id(&self, r: &R, index: usize) -> String {
        match &self.row_id {
            Some(f) => f(r),
            None => index.to_string(),
        }
    }

    fn row_key(&self, r: &R, index: usize) -> String {
        format!("{}-row-{}", self.key, self.id(r, index))
    }

    fn build(&self, r: &R, index: usize, count: usize) -> El {
        let t = &self.t;
        let id = self.id(r, index);
        let selected = self.selected.as_ref().map(|set| set.contains(&id));
        let mut e = body_row(t, index, count, ROW_HEIGHT).key(format!("{}-row-{id}", self.key));
        if let Some(on) = selected {
            let mut check = Checkbox::new(on);
            if let Some(wire) = &self.check {
                check = wire(check, id.clone(), !on);
            }
            // The checkbox names itself; with a visible label it would draw the text.
            let name = self.row_label.as_ref().map_or_else(|| format!("row {}", index + 1), |f| f(r));
            let check = check.build(t).key("select").label(format!("Select {name}"));
            e = e.child(aria_cell(el().w(CHECK_COLUMN).h(ROW_HEIGHT).center().child(check), false, Some(1), None));
        }
        let offset = usize::from(selected.is_some()) + 1;
        for (i, column) in self.columns.iter().enumerate() {
            let cell = cell_box(column.width, column.end, ROW_HEIGHT)
                .key(format!("cell-{}", column.id))
                .child((column.cell)(r, t));
            e = e.child(aria_cell(cell, false, Some(i + offset), None));
        }
        aria_row(e, selected, Some(index + 2), None)
    }
}

/// The data table: typed columns over the app's rows.
///
/// The app owns everything that changes: it sorts and slices the rows it passes, keeps the
/// sort, the selected ids and the page, and updates them in the handlers.
///
/// ```
/// # use notra_ui::{DataTable, DataTableColumn, Theme, TableWidth};
/// # struct Prompt { id: u32, text: String, position: Option<u32> }
/// # struct App { prompts: Vec<Prompt> }
/// # let (t, mut layer) = (Theme::notra(false), Vec::new());
/// # let s = App { prompts: vec![Prompt { id: 1, text: "best notes app".into(), position: Some(1) }] };
/// let table = DataTable::new("prompts", &s.prompts)
///     .label("Prompts")
///     .row_id(|p: &Prompt| p.id.to_string())
///     .column(DataTableColumn::text("prompt", "Prompt", |p: &Prompt| p.text.clone()).width(TableWidth::Fr(2.0)).sortable(true))
///     .column(DataTableColumn::text("position", "Position", |p: &Prompt| p.position.map_or("–".into(), |n| format!("#{n}"))).end())
///     .on_sort(|_: &mut App, _column: &str, _next| {})
///     .build(&t, &mut layer);
/// ```
#[must_use]
pub struct DataTable<'a, R> {
    key: String,
    rows: &'a [R],
    label: String,
    columns: Vec<DataTableColumn<R>>,
    row_id: Option<RowText<R>>,
    row_label: Option<RowText<R>>,
    sort: Option<(String, TableSortDir)>,
    sort_wire: Option<SortWire>,
    selected: Option<&'a HashSet<String>>,
    check_row: Option<RowCheckWire>,
    check_all: Option<AllCheckWire>,
    pagination: Option<DataTablePagination>,
    page_wire: Option<PageWire>,
    size_wire: Option<SelectWire>,
    toolbar: Option<El>,
    empty: Option<El>,
    loading: bool,
    loading_more: bool,
    height: Option<f32>,
    rows_wire: Option<RowsWire<R>>,
    viewport_wire: Option<ViewportWire>,
}

impl<'a, R: 'static> DataTable<'a, R> {
    /// A table over `rows`: the rows to show now, already sorted and sliced to the page. Its
    /// parts are keyed from `key`: `{key}-row-{id}`, `{key}-sort-{column}`, `{key}-select-all`,
    /// `{key}-prev`, `{key}-next`, `{key}-page-size`.
    pub fn new(key: impl Into<String>, rows: &'a [R]) -> Self {
        DataTable {
            key: key.into(),
            rows,
            label: "Table".into(),
            columns: Vec::new(),
            row_id: None,
            row_label: None,
            sort: None,
            sort_wire: None,
            selected: None,
            check_row: None,
            check_all: None,
            pagination: None,
            page_wire: None,
            size_wire: None,
            toolbar: None,
            empty: None,
            loading: false,
            loading_more: false,
            height: None,
            rows_wire: None,
            viewport_wire: None,
        }
    }

    /// The table's name for assistive technology.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn column(mut self, column: DataTableColumn<R>) -> Self {
        self.columns.push(column);
        self
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = DataTableColumn<R>>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// A stable id for each row: it keys the row and is what selection stores. Without one,
    /// rows are identified by their position, which breaks selection when rows move.
    pub fn row_id(mut self, f: impl Fn(&R) -> String + 'static) -> Self {
        self.row_id = Some(Rc::new(f));
        self
    }

    /// What a row is called in its checkbox's accessible name ("Select {name}"). Without it
    /// the row's id is used.
    pub fn row_label(mut self, f: impl Fn(&R) -> String + 'static) -> Self {
        self.row_label = Some(Rc::new(f));
        self
    }

    /// The column the rows are sorted by, and which way. A headless `TableState::sort()` fits.
    pub fn sort(mut self, sort: Option<(&str, TableSortDir)>) -> Self {
        self.sort = sort.map(|(id, dir)| (id.to_owned(), dir));
        self
    }

    /// Called when a sortable header is pressed, with the column's id and the sort to apply:
    /// ascending, then descending, then `None` for unsorted.
    pub fn on_sort<S: 'static>(mut self, f: impl Fn(&mut S, &str, Option<TableSortDir>) + 'static) -> Self {
        let f = Rc::new(f);
        self.sort_wire = Some(Rc::new(move |column: &str, next| {
            let (f, column) = (f.clone(), column.to_owned());
            TxHandler::new(move |s: &mut S, _: &mut rune::Tx| f(s, &column, next))
        }));
        self
    }

    /// Shows a checkbox column. `selected` holds the ids of the selected rows.
    pub fn selection(mut self, selected: &'a HashSet<String>) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Called when a row's checkbox is pressed, with the row's id and whether it is now
    /// selected.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool) + 'static) -> Self {
        let f = Rc::new(f);
        self.check_row = Some(Rc::new(move |check: Checkbox, id: String, next: bool| {
            let f = f.clone();
            check.on_toggle(move |s: &mut S| f(s, &id, next))
        }));
        self
    }

    /// Called when the header checkbox is pressed, with whether every shown row should be
    /// selected. It shows a dash while only some are.
    pub fn on_select_all<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.check_all =
            Some(Box::new(move |check: Checkbox, next: bool| check.on_toggle(move |s: &mut S| f(s, next))));
        self
    }

    /// Shows the paging footer.
    pub fn pagination(mut self, pagination: DataTablePagination) -> Self {
        self.pagination = Some(pagination);
        self
    }

    /// Called with the page to show (counted from 1) when Previous or Next is pressed.
    pub fn on_page<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        let f = Rc::new(f);
        self.page_wire = Some(Rc::new(move |page: usize| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut rune::Tx| f(s, page))
        }));
        self
    }

    /// Shows the page-size select in the footer. `open` is called with whether its list should
    /// be open; `choose` with the chosen size. Go back to the first page there.
    pub fn on_page_size<S: 'static>(
        mut self,
        open: impl Fn(&mut S, bool) + 'static,
        choose: impl Fn(&mut S, usize) + 'static,
    ) -> Self {
        let open = Rc::new(open);
        self.size_wire = Some(Box::new(move |select: Select, is_open: bool| {
            let (toggle, close) = (open.clone(), open);
            select.on_toggle(move |s: &mut S| toggle(s, !is_open)).on_close(move |s: &mut S| close(s, false)).on_choose(
                move |s: &mut S, id: &str| {
                    if let Ok(size) = id.parse() {
                        choose(s, size);
                    }
                },
            )
        }));
        self
    }

    /// A row above the column headers on its own card, for summaries or filters that belong
    /// to the table.
    pub fn toolbar(mut self, toolbar: El) -> Self {
        self.toolbar = Some(toolbar);
        self
    }

    /// What shows when there are no rows: text or a [`table_empty`] block.
    pub fn empty(mut self, empty: El) -> Self {
        self.empty = Some(empty);
        self
    }

    /// Rows are on their way: an empty table fills with skeleton rows, and a table that has
    /// rows dims.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The height of the body in points. It sizes the empty state, and the viewport of an
    /// infinite table.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Infinite scroll: the body keeps [`DataTable::height`] (440 points unless set), scrolls,
    /// and builds only the rows in view. `rows` reads the same rows from the app's state,
    /// because rows that scroll into view are built after the view ran.
    pub fn infinite<S: 'static>(mut self, rows: impl for<'s> Fn(&'s S) -> &'s [R] + 'static) -> Self {
        let rows = Rc::new(rows);
        self.rows_wire = Some(Box::new(move |stack: El, count: usize, builder: RowBuilder<R>| {
            let (keys, key_rows) = (builder.clone(), rows.clone());
            stack.growth(GrowthSpec::default()).virtual_rows(
                count,
                ROW_HEIGHT,
                move |s: &S, i| match key_rows(s).get(i) {
                    Some(r) => Cow::Owned(keys.row_key(r, i)),
                    None => Cow::Owned(format!("{}-row-gone-{i}", keys.key)),
                },
                move |s: &S, i| {
                    let all = rows(s);
                    match all.get(i) {
                        Some(r) => builder.build(r, i, all.len()),
                        None => el().h(ROW_HEIGHT),
                    }
                },
            )
        }));
        self
    }

    /// For an infinite table: called when the reader comes within four rows of the end. Leave
    /// it out while a page loads or when nothing is left.
    pub fn on_end_reached<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.viewport_wire = Some(Box::new(move |viewport: El| {
            viewport.on_scroll_tail_gap(4.0 * ROW_HEIGHT, move |s: &mut S, far: bool| {
                if !far {
                    f(s);
                }
            })
        }));
        self
    }

    /// For an infinite table: shows skeleton rows under the list while the next page loads.
    pub fn loading_more(mut self, loading: bool) -> Self {
        self.loading_more = loading;
        self
    }

    fn header(&mut self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.c;
        let mut header =
            aria_row(row().key(format!("{}-header", self.key)).w_full().h(HEADER_HEIGHT), None, Some(1), None);
        if let Some(selected) = self.selected {
            let ids: Vec<String> = self.rows.iter().enumerate().map(|(i, r)| self.id_of(r, i)).collect();
            let on = ids.iter().filter(|id| selected.contains(*id)).count();
            let all = !ids.is_empty() && on == ids.len();
            let mut check = Checkbox::new(all).indeterminate(on > 0 && !all).disabled(ids.is_empty());
            if let Some(wire) = self.check_all.take() {
                check = wire(check, !all);
            }
            let check = check.build(t).key(format!("{}-select-all", self.key)).label("Select all rows");
            header = header.child(aria_column_header(
                el().w(CHECK_COLUMN).h(HEADER_HEIGHT).center().child(check),
                "Select",
                None,
                Some(1),
            ));
        }
        let offset = usize::from(self.selected.is_some()) + 1;
        for (i, column) in self.columns.iter().enumerate() {
            let sort = self.sort.as_ref().filter(|(id, _)| *id == column.id).map(|(_, dir)| *dir);
            // A sortable header turns to the foreground colour under the pointer and while it sorts.
            let ink = if sort.is_some() { c.foreground } else { c.muted_foreground };
            let mut label = text(column.header.clone()).font(medium(t.ty.sm)).color(ink).truncate().a11y_hidden();
            if column.sortable {
                label = label.group_color(c.foreground);
            }
            let mut cell = cell_box(column.width, column.end, HEADER_HEIGHT).gap(4.0);
            let arrow = column.sortable.then(|| {
                // One arrow that turns over for descending and fades up while its column sorts:
                // Notra's `transition-[rotate,opacity] duration-fast ease-out`.
                let turn = css(150.0, ease::OUT);
                let down = sort == Some(TableSortDir::Descending);
                icon(&icons::CHEVRON_UP, 14.0)
                    .key("sort-arrow")
                    .color(ink)
                    .group_color(c.foreground)
                    .opacity(if sort.is_some() { 1.0 } else { 0.35 })
                    .rotate(if down { std::f32::consts::PI } else { 0.0 })
                    .opacity_motion(turn)
                    .rotate_motion(turn)
                    .a11y_hidden()
            });
            // A trailing column keeps its label against the edge, so the arrow leads.
            if column.end {
                cell = cell.children(arrow).child(label);
            } else {
                cell = cell.child(label).children(arrow);
            }
            if let Some(hint) = &column.hint {
                let mark = icon(&icons::INFO, 13.0).color(c.muted_foreground).opacity(0.6);
                cell = cell.child(
                    Tooltip::new(format!("{}-hint-{}", self.key, column.id), hint.clone())
                        .trigger(mark)
                        .build(t, layer),
                );
            }
            if column.sortable {
                cell = cell
                    .key(format!("{}-sort-{}", self.key, column.id))
                    .hover_group()
                    .hover_motion(css(150.0, ease::IN_OUT), css(150.0, ease::IN_OUT))
                    .focusable(true)
                    .press_on_return();
                cell = t.focus_ring(cell).focus_ring_radius(8.0);
                if let Some(wire) = &self.sort_wire {
                    let current = self.sort.as_ref().map(|(id, dir)| (id.as_str(), *dir));
                    cell = cell.on_press(wire(&column.id, cycle_sort_optional(current, &column.id)));
                }
            }
            header = header.child(aria_column_header(cell, column.header.clone(), sort, Some(i + offset)));
        }
        header
    }

    fn id_of(&self, r: &R, index: usize) -> String {
        match &self.row_id {
            Some(f) => f(r),
            None => index.to_string(),
        }
    }

    fn skeleton_rows(&self, t: &Theme, rows: usize, first: usize, count: usize) -> Vec<El> {
        (0..rows)
            .map(|n| {
                let mut e =
                    body_row(t, first + n, count, ROW_HEIGHT).key(format!("{}-skeleton-{n}", self.key)).a11y_hidden();
                if self.selected.is_some() {
                    e = e.child(el().w(CHECK_COLUMN).h(ROW_HEIGHT).center().child(skeleton_bar(t, 16.0)));
                }
                for (i, column) in self.columns.iter().enumerate() {
                    let bar = skeleton_bar(t, [120.0, 72.0, 56.0, 40.0][(i + n) % 4]);
                    e = e.child(cell_box(column.width, column.end, ROW_HEIGHT).child(bar));
                }
                e
            })
            .collect()
    }

    fn footer(&mut self, t: &Theme, layer: &mut Vec<El>) -> Option<El> {
        let p = self.pagination.take()?;
        let c = &t.c;
        let small = t.ty.xs;
        let mut start = row().center_y();
        if let Some(wire) = self.size_wire.take() {
            let select = Select::new(format!("{}-page-size", self.key))
                .label("Rows per page")
                .variant(SelectVariant::Ghost)
                .size(SelectSize::Sm)
                .options(p.sizes.iter().map(|n| SelectOption::new(n.to_string(), format!("Show {n}"))))
                .value(Some(&p.page_size.to_string()))
                .open(p.size_open);
            start = start.child(wire(select, p.size_open).build(t, layer));
        } else if let Some(range) = &p.range {
            start = start.pl(10.0).child(text(range.clone()).font(tabular(small)).color(c.muted_foreground));
        }
        let page_text = match p.page_count {
            Some(n) => format!("Page {} of {n}", p.page),
            None => format!("Page {}", p.page),
        };
        let step = |glyph: &'static Icon, label: &str, key: String, to: Option<usize>| {
            let handler = to.and_then(|page| self.page_wire.as_ref().map(|wire| wire(page)));
            Button::icon_only(glyph, label)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .disabled(handler.is_none())
                .build_with(t, handler)
                .key(key)
        };
        let prev = step(
            &icons::CHEVRON_LEFT,
            "Go to previous page",
            format!("{}-prev", self.key),
            (p.page > 1).then(|| p.page - 1),
        );
        let next = step(
            &icons::CHEVRON_RIGHT,
            "Go to next page",
            format!("{}-next", self.key),
            p.has_next.then_some(p.page + 1),
        );
        let end = row()
            .role("navigation")
            .label("Pagination")
            .center_y()
            .gap(12.0)
            .child(text(page_text).key(format!("{}-page", self.key)).font(tabular(small)).color(c.muted_foreground))
            .child(row().gap(4.0).child(prev).child(next));
        Some(
            row()
                .key(format!("{}-footer", self.key))
                .w_full()
                .h(44.0)
                .pl(6.0)
                .pr(16.0)
                .center_y()
                .justify_between()
                .child(start)
                .child(end),
        )
    }

    /// Returns the table and pushes what it opens (the page-size list, header hints) into
    /// `layer`.
    pub fn build(mut self, t: &Theme, layer: &mut Vec<El>) -> El {
        let header = self.header(t, layer);
        let footer = self.footer(t, layer);
        let count = self.rows.len();
        let builder = RowBuilder {
            t: *t,
            key: self.key.clone(),
            columns: Rc::from(std::mem::take(&mut self.columns)),
            row_label: self.row_label.take(),
            row_id: self.row_id.clone(),
            selected: self.selected.map(|set| Rc::new(set.clone())),
            check: self.check_row.take(),
        };
        // The skeleton helper reads the columns; give it the shared copy back.
        self.columns = builder.columns.to_vec();

        let infinite = self.rows_wire.is_some();
        let height = self.height.unwrap_or(if infinite { 440.0 } else { 240.0 });
        let body = if count == 0 && self.loading {
            col().w_full().children(self.skeleton_rows(t, 5, 0, 5))
        } else if count == 0 {
            let empty = self.empty.take().unwrap_or_else(|| text("No data").font(t.ty.sm).color(t.c.muted_foreground));
            col().w_full().h(height).center().child(empty)
        } else if let Some(wire) = self.rows_wire.take() {
            let stack = wire(col().key(format!("{}-rows", self.key)).w_full(), count, builder);
            let mut viewport = col().key(format!("{}-viewport", self.key)).w_full().h(height).clip_rounded(BODY_RADIUS);
            viewport = viewport.scroll(ScrollSpec { stick_bottom: false }).child(stack);
            if self.loading_more {
                viewport = viewport.children(self.skeleton_rows(t, 3, count, count + 3));
            }
            match self.viewport_wire.take() {
                Some(wire) => wire(viewport),
                None => viewport,
            }
        } else {
            let mut rows = col().key(format!("{}-rows", self.key)).w_full();
            for (index, r) in self.rows.iter().enumerate() {
                rows = rows.child(builder.build(r, index, count));
            }
            // Rows dim while a page loads: `opacity-60 transition-opacity duration-200`.
            rows.opacity(if self.loading { 0.6 } else { 1.0 }).opacity_motion(css(200.0, ease::IN_OUT))
        };

        let columns = self.columns.len() + usize::from(self.selected.is_some());
        let e = frame(t, self.toolbar.take(), header, body, footer).key(self.key.clone());
        aria_table(e, TableRole::Table, Some(&self.label), Some(count + 1), Some(columns))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use rune::{Cx, El, Env, Runtime, col};

    use crate::{DataTable, DataTableColumn, DataTablePagination, TableSortDir, TableWidth, Theme};

    struct Prompt {
        id: u32,
        text: &'static str,
        position: u32,
    }

    struct App {
        rows: Vec<Prompt>,
        sort: Option<(String, TableSortDir)>,
        selected: HashSet<String>,
        page: usize,
        page_size: usize,
        size_open: bool,
        ends: u32,
    }

    fn app() -> App {
        App {
            rows: vec![
                Prompt { id: 1, text: "best AI meeting notes app", position: 3 },
                Prompt { id: 2, text: "alternatives to Quillboard", position: 1 },
                Prompt { id: 3, text: "tools that summarize Zoom calls", position: 2 },
            ],
            sort: None,
            selected: HashSet::new(),
            page: 1,
            page_size: 10,
            size_open: false,
            ends: 0,
        }
    }

    fn table<'a>(s: &'a App) -> DataTable<'a, Prompt> {
        DataTable::new("prompts", &s.rows)
            .label("Prompts")
            .row_id(|p: &Prompt| p.id.to_string())
            .row_label(|p: &Prompt| p.text.to_owned())
            .column(
                DataTableColumn::text("prompt", "Prompt", |p: &Prompt| p.text.to_owned())
                    .width(TableWidth::Fr(2.0))
                    .sortable(true),
            )
            .column(
                DataTableColumn::text("position", "Position", |p: &Prompt| format!("#{}", p.position))
                    .end()
                    .sortable(true),
            )
            .sort(s.sort.as_ref().map(|(id, dir)| (id.as_str(), *dir)))
            .on_sort(|s: &mut App, column: &str, next| {
                s.sort = next.map(|dir| (column.to_owned(), dir));
                s.rows.sort_by(|a, b| match (column, next) {
                    ("position", Some(dir)) => dir.apply(a.position.cmp(&b.position)),
                    ("prompt", Some(dir)) => dir.apply(a.text.cmp(b.text)),
                    _ => a.id.cmp(&b.id),
                });
            })
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let table = table(s)
            .selection(&s.selected)
            .on_select(|s: &mut App, id: &str, on: bool| {
                if on {
                    s.selected.insert(id.to_owned());
                } else {
                    s.selected.remove(id);
                }
            })
            .on_select_all(|s: &mut App, on: bool| {
                s.selected = if on { s.rows.iter().map(|p| p.id.to_string()).collect() } else { HashSet::new() };
            })
            .pagination(DataTablePagination::new(s.page, 4, s.page_size).size_open(s.size_open))
            .on_page(|s: &mut App, page| s.page = page)
            .on_page_size(|s: &mut App, open| s.size_open = open, |s: &mut App, size| s.page_size = size)
            .build(&t, &mut layer);
        crate::root(col().w_full().padding(16.0).child(table), layer)
    }

    fn infinite_view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let table = table(s)
            .height(96.0)
            .infinite(|s: &App| &s.rows)
            .on_end_reached(|s: &mut App| s.ends += 1)
            .build(&t, &mut layer);
        crate::root(col().w_full().padding(16.0).child(table), layer)
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    fn runtime(view: fn(&App, &mut Cx<App>) -> El) -> Runtime<App> {
        let mut rt = Runtime::new(app(), view, (720.0, 420.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    #[test]
    fn a_sortable_header_cycles_ascending_descending_and_unsorted() {
        let mut rt = runtime(view);
        tap(&mut rt, "prompts-sort-position");
        assert_eq!(rt.state.sort, Some(("position".to_owned(), TableSortDir::Ascending)));
        assert_eq!(rt.state.rows[0].id, 2, "the app sorted its rows");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Position"), "the header is named: {tree}");
        tap(&mut rt, "prompts-sort-position");
        assert_eq!(rt.state.sort, Some(("position".to_owned(), TableSortDir::Descending)));
        tap(&mut rt, "prompts-sort-position");
        assert_eq!(rt.state.sort, None);
    }

    #[test]
    fn row_checkboxes_and_select_all_report_to_the_app() {
        let mut rt = runtime(view);
        tap(&mut rt, "prompts-row-2/select");
        assert!(rt.state.selected.contains("2") && rt.state.selected.len() == 1);
        tap(&mut rt, "prompts-select-all");
        assert_eq!(rt.state.selected.len(), 3, "with some selected, the header selects all");
        tap(&mut rt, "prompts-select-all");
        assert!(rt.state.selected.is_empty(), "with all selected, the header clears");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Select alternatives to Quillboard"), "row checkboxes are named by their row: {tree}");
    }

    #[test]
    fn the_footer_pages_and_changes_the_page_size() {
        let mut rt = runtime(view);
        tap(&mut rt, "prompts-prev");
        assert_eq!(rt.state.page, 1, "Previous is disabled on the first page");
        tap(&mut rt, "prompts-next");
        assert_eq!(rt.state.page, 2);
        tap(&mut rt, "prompts-page-size-trigger");
        assert!(rt.state.size_open);
        tap(&mut rt, "prompts-page-size-option-30");
        assert_eq!(rt.state.page_size, 30);
    }

    #[test]
    fn an_infinite_table_builds_rows_from_state_and_asks_for_more_at_the_end() {
        let mut rt = runtime(infinite_view);
        settle(&mut rt);
        assert!(rt.find("prompts-row-1").is_some(), "the first row is built from the app's rows");
        assert!(rt.state.ends > 0, "three rows end within four rows of the viewport's bottom");
    }

    #[test]
    fn the_sort_arrow_fades_up_in_150_ms_when_its_column_sorts() {
        let mut rt = runtime(view);
        let arrow = |rt: &Runtime<App>| rt.presented("prompts-sort-position/sort-arrow").expect("the arrow is drawn").1;
        assert!((arrow(&rt) - 0.35).abs() < 0.01, "an idle column's arrow is faint");
        let (x, y) = rt.find("prompts-sort-position").expect("the header is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let mut seen = Vec::new();
        for _ in 0..12 {
            rt.frame(1.0 / 60.0);
            seen.push(arrow(&rt));
        }
        // Notra: `transition-[rotate,opacity] duration-fast ease-out`, its strong ease-out.
        let want = 0.35 + 0.65 * crate::ease::OUT.eval(100.0 / 150.0);
        assert!((seen[5] - want).abs() < 0.04, "100 ms in the arrow is at {}, Notra is {want}; {seen:?}", seen[5]);
        assert!(seen[9] > 0.99, "whole at 150 ms: {seen:?}");
    }
}
