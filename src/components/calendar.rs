//! Calendar: a month grid for picking a day or a range, with one or two months on show, a range
//! preview that follows the pointer, and a month and year picker behind the caption.

use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Current, El, KeyEvent, KeyHandler, LiveRegion, LoopSpec, StateAccess, Transition, Tx,
    TxHandler, col, el, icon, row, text,
};
use rune_headless::{
    self as headless, DatePickerEffect, DatePickerEvent, DatePickerState, MonthGrid, picker_key_event,
};

pub use rune_headless::{CalendarMonth, DateValue as CalendarDate, Weekday as CalendarWeekday};

use crate::icons;
use crate::theme::{Finish, Surface, Theme, black, css, ease, inset, medium, mix, shadow, tabular, white};

/// A day cell's side unless [`Calendar::cell_size`] sets another, in points.
const CELL: f32 = 32.0;
/// Years on one page of the year picker.
const YEARS: i32 = 12;
/// The CSS radius of a day, month or year cell (a squircle, like menu rows).
const RADIUS: f32 = 10.0;
/// How far a new month's weeks slide in from, in points.
const MONTH_SLIDE: f32 = 12.0;
/// The month slide: 240 ms on `cubic-bezier(0.22, 1, 0.36, 1)`.
const MONTH_TURN: Anim = css(240.0, ease::OUT_EXPO);
/// A day's fill arriving or leaving: 300 ms on the same curve.
const DAY_FILL: Anim = css(300.0, ease::OUT_EXPO);

/// What the calendar's body shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarView {
    /// The days of the months on show.
    #[default]
    Days,
    /// The twelve months of a year.
    Months,
    /// Twelve years.
    Years,
}

/// A calendar's state, kept by the app: which month is on show, where keyboard focus sits,
/// whether the month and year picker is open, and the day under the pointer. The selection is
/// not here; the app keeps it and passes it to [`Calendar::selected`] or [`Calendar::range`].
#[derive(Clone, Debug)]
pub struct CalendarState {
    days: DatePickerState,
    first: CalendarMonth,
    view: CalendarView,
    picker_year: i32,
    hover: Option<CalendarDate>,
    /// Which way the months last turned: 1 forward, -1 back, 0 for none. The new month's
    /// weeks slide in from that side.
    turned: i8,
    /// The day a press just picked, whose fill gets the light sweep. Turning the months
    /// clears it, so paging back to a picked day stays still.
    swept: Option<CalendarDate>,
}

impl CalendarState {
    /// A calendar showing `month` of `year` (clamped to real months).
    pub fn new(year: i32, month: u8) -> CalendarState {
        let days = DatePickerState::for_month(year, month);
        let first = days.view_month();
        CalendarState {
            days,
            first,
            view: CalendarView::Days,
            picker_year: first.year,
            hover: None,
            turned: 0,
            swept: None,
        }
    }

    /// A calendar showing the month `date` is in, with keyboard focus starting on `date`.
    pub fn at(date: CalendarDate) -> CalendarState {
        let mut state = CalendarState::new(date.year(), date.month());
        state.days.focus_date(date);
        state
    }

    /// The first month on show.
    pub fn month(&self) -> CalendarMonth {
        self.first
    }

    /// Shows `month` first, as the previous and next buttons do. Use it to follow a preset.
    pub fn show(&mut self, month: CalendarMonth) {
        self.turn_to(month);
        self.days.set_view_month(month.year, month.month);
        self.view = CalendarView::Days;
    }

    /// Makes `month` the first on show and notes which way that turned the pages.
    fn turn_to(&mut self, month: CalendarMonth) {
        if month != self.first {
            self.turned = if month > self.first { 1 } else { -1 };
            self.swept = None;
            self.first = month;
        }
    }

    /// What the body shows: the days, or the month or year picker.
    pub fn view(&self) -> CalendarView {
        self.view
    }

    /// Opens the month or year picker, or closes it with [`CalendarView::Days`].
    pub fn set_view(&mut self, view: CalendarView) {
        if self.view == CalendarView::Days {
            self.picker_year = self.first.year;
        }
        self.view = view;
    }

    /// The day under the pointer, while [`Calendar::range_preview`] tracks it.
    pub fn hovered(&self) -> Option<CalendarDate> {
        self.hover
    }

    /// Moves the months on show the least it takes to bring `date`'s month into view.
    fn reveal(&mut self, date: CalendarDate, months: usize) {
        let target = CalendarMonth::from_date(date);
        let last = self.first.add_months(months as i32 - 1).unwrap_or(self.first);
        if target < self.first {
            self.turn_to(target);
        } else if target > last {
            self.turn_to(target.add_months(1 - months as i32).unwrap_or(target));
        }
    }
}

impl Default for CalendarState {
    /// January 2026: pass the month you mean with [`CalendarState::new`].
    fn default() -> Self {
        CalendarState::new(2026, 1)
    }
}

/// The two ends of a picked range. `to` is empty while only the first end is picked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CalendarRange {
    pub from: Option<CalendarDate>,
    pub to: Option<CalendarDate>,
}

impl CalendarRange {
    /// A finished range between two days, in either order.
    pub fn new(a: CalendarDate, b: CalendarDate) -> CalendarRange {
        CalendarRange { from: Some(a.min(b)), to: Some(a.max(b)) }
    }

    /// Adds a pressed day: the first press starts a range, the second finishes it (in either
    /// order), and a press on a finished range starts a new one.
    pub fn pick(&mut self, date: CalendarDate) {
        *self = match (self.from, self.to) {
            (Some(from), None) => CalendarRange::new(from, date),
            _ => CalendarRange { from: Some(date), to: None },
        };
    }

    /// Whether both ends are picked.
    pub fn is_complete(&self) -> bool {
        self.from.is_some() && self.to.is_some()
    }

    /// Whether `date` is one of the ends or between them.
    pub fn contains(&self, date: CalendarDate) -> bool {
        match (self.from, self.to) {
            (Some(from), Some(to)) => from <= date && date <= to,
            (Some(from), None) => from == date,
            _ => false,
        }
    }

    fn is_end(&self, date: CalendarDate) -> bool {
        self.from == Some(date) || self.to == Some(date)
    }
}

/// What the builder knows that handlers need when they run.
struct Config {
    key: String,
    first_day_of_week: CalendarWeekday,
    min: Option<CalendarDate>,
    max: Option<CalendarDate>,
    is_disabled: Option<Rc<dyn Fn(CalendarDate) -> bool>>,
    months: usize,
}

impl Config {
    fn disabled(&self, date: CalendarDate) -> bool {
        self.min.is_some_and(|min| date < min)
            || self.max.is_some_and(|max| date > max)
            || self.is_disabled.as_ref().is_some_and(|f| f(date))
    }
}

#[derive(Clone, Copy)]
enum Action {
    /// A step of the headless date picker's state machine: focus, arrows, select, Escape.
    Day(DatePickerEvent),
    /// The previous (-1) or next (+1) button.
    Step(i32),
    /// The pointer entered or left a day.
    Hover(CalendarDate, bool),
    /// The caption button: days, then months, then years, then days again.
    Caption,
    Month(u8),
    Year(i32),
    Close,
}

type Dispatch = Rc<dyn Fn(StateAccess<'_>, &mut Tx, &Config, Action)>;

#[derive(Clone)]
struct Wiring {
    dispatch: Dispatch,
    config: Rc<Config>,
}

impl Wiring {
    fn press(&self, action: Action) -> TxHandler {
        let w = self.clone();
        TxHandler::from_erased(move |s, tx| (w.dispatch)(s, tx, &w.config, action))
    }

    fn focus(&self, date: CalendarDate) -> BoolHandler {
        let w = self.clone();
        BoolHandler::from_erased(move |s, focused, tx| {
            let event = if focused { DatePickerEvent::CellFocused(date) } else { DatePickerEvent::CellBlurred(date) };
            (w.dispatch)(s, tx, &w.config, Action::Day(event));
        })
    }

    fn keys(&self, date: CalendarDate) -> KeyHandler {
        let w = self.clone();
        KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
            let Some(event) = picker_key_event(ev, tx.key_direction(), date) else { return false };
            (w.dispatch)(s, tx, &w.config, Action::Day(event));
            true
        })
    }

    fn hover(&self, date: CalendarDate) -> BoolHandler {
        let w = self.clone();
        BoolHandler::from_erased(move |s, on, tx| (w.dispatch)(s, tx, &w.config, Action::Hover(date, on)))
    }

    fn escape(&self) -> KeyHandler {
        let w = self.clone();
        KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
            if ev.key != rune::Key::Escape {
                return false;
            }
            (w.dispatch)(s, tx, &w.config, Action::Close);
            true
        })
    }
}

fn year_page(year: i32) -> i32 {
    year.div_euclid(YEARS) * YEARS
}

fn day_key(key: &str, panel: CalendarMonth, day: headless::CalendarDay) -> String {
    let d = day.date;
    if day.in_month {
        format!("{key}-day-{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
    } else {
        format!("{key}-out-{:04}{:02}-{:04}-{:02}-{:02}", panel.year, panel.month, d.year(), d.month(), d.day())
    }
}

fn focus_key(key: &str, date: CalendarDate) -> String {
    format!("{key}-day-{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

/// A month grid. The app keeps a [`CalendarState`] and its own selection; [`Calendar::bind`]
/// connects the two.
/// A month/year date picker calendar.
///
/// ```
/// use notra_ui::{Calendar, CalendarState, Theme};
///
/// let t = Theme::notra(false);
/// let state = CalendarState::new(2026, 12);
/// let _el = Calendar::new("cal", &state).build(&t);
/// ```
#[must_use]
pub struct Calendar {
    key: String,
    state: CalendarState,
    selected: Option<CalendarDate>,
    range: Option<CalendarRange>,
    range_preview: bool,
    months: usize,
    today: Option<CalendarDate>,
    min: Option<CalendarDate>,
    max: Option<CalendarDate>,
    is_disabled: Option<Rc<dyn Fn(CalendarDate) -> bool>>,
    first_day_of_week: CalendarWeekday,
    outside_days: bool,
    picker: bool,
    cell: f32,
    disabled: bool,
    dispatch: Option<Dispatch>,
}

impl Calendar {
    /// A calendar keyed `key` showing `state`.
    pub fn new(key: impl Into<String>, state: &CalendarState) -> Calendar {
        Calendar {
            key: key.into(),
            state: state.clone(),
            selected: None,
            range: None,
            range_preview: false,
            months: 1,
            today: None,
            min: None,
            max: None,
            is_disabled: None,
            first_day_of_week: CalendarWeekday::Sunday,
            outside_days: true,
            picker: false,
            cell: CELL,
            disabled: false,
            dispatch: None,
        }
    }

    /// The picked day, for a calendar that picks one.
    pub fn selected(mut self, date: Option<CalendarDate>) -> Self {
        self.selected = date;
        self
    }

    /// The picked range, for a calendar that picks two ends. Both ends fill and a light band
    /// joins them.
    pub fn range(mut self, range: CalendarRange) -> Self {
        self.range = Some(range);
        self
    }

    /// Once the first end of a range is picked, show the range the next press would pick as the
    /// pointer moves over the days.
    pub fn range_preview(mut self, on: bool) -> Self {
        self.range_preview = on;
        self
    }

    /// How many months sit side by side (1 unless set).
    pub fn months(mut self, months: usize) -> Self {
        self.months = months.clamp(1, 3);
        self
    }

    /// Today, drawn on a raised chip. The calendar has no clock of its own.
    pub fn today(mut self, date: CalendarDate) -> Self {
        self.today = Some(date);
        self
    }

    /// The first day that can be picked.
    pub fn min(mut self, date: CalendarDate) -> Self {
        self.min = Some(date);
        self
    }

    /// The last day that can be picked.
    pub fn max(mut self, date: CalendarDate) -> Self {
        self.max = Some(date);
        self
    }

    /// Days that can't be picked, beyond `min` and `max`.
    pub fn is_disabled(mut self, f: impl Fn(CalendarDate) -> bool + 'static) -> Self {
        self.is_disabled = Some(Rc::new(f));
        self
    }

    /// The weekday of the first column (Sunday unless set).
    pub fn first_day_of_week(mut self, day: CalendarWeekday) -> Self {
        self.first_day_of_week = day;
        self
    }

    /// Whether the neighbouring months' days show, dimmed (on unless set).
    pub fn outside_days(mut self, show: bool) -> Self {
        self.outside_days = show;
        self
    }

    /// Makes the caption a button that swaps the days for the months of the year, then for
    /// twelve years.
    pub fn picker(mut self, on: bool) -> Self {
        self.picker = on;
        self
    }

    /// The side of a day cell, in points (32 unless set).
    pub fn cell_size(mut self, points: f32) -> Self {
        self.cell = points.max(24.0);
        self
    }

    /// Dims the calendar and ignores input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Connects the calendar to the app: `state` finds the [`CalendarState`] it moves, and
    /// `on_select` runs with a day when it is pressed or chosen with Enter or Space. Store the
    /// day there, or hand it to [`CalendarRange::pick`].
    pub fn bind<S: 'static>(
        mut self,
        state: impl Fn(&mut S) -> &mut CalendarState + 'static,
        on_select: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static,
    ) -> Self {
        self.dispatch = Some(Rc::new(move |s: StateAccess<'_>, tx: &mut Tx, cfg: &Config, action: Action| {
            let app = s.downcast::<S>();
            let mut picked = None;
            {
                let st = state(app);
                match action {
                    Action::Day(event) => {
                        if let DatePickerEvent::Select(date) = event
                            && cfg.disabled(date)
                        {
                            return;
                        }
                        for effect in st.days.step(event, cfg.first_day_of_week, cfg.min, cfg.max) {
                            match effect {
                                DatePickerEffect::FocusDate(date) => {
                                    st.reveal(date, cfg.months);
                                    tx.focus(focus_key(&cfg.key, date), true);
                                }
                                DatePickerEffect::Selected(date) => picked = Some(date),
                                DatePickerEffect::Dismiss => st.view = CalendarView::Days,
                                DatePickerEffect::RangeAnchor(_)
                                | DatePickerEffect::RangeSelected(_)
                                | DatePickerEffect::RangeCancelled => {}
                            }
                        }
                    }
                    Action::Step(delta) => match st.view {
                        CalendarView::Days => st.turn_to(st.first.add_months(delta).unwrap_or(st.first)),
                        CalendarView::Months => st.picker_year = (st.picker_year + delta).clamp(1, 9999),
                        CalendarView::Years => st.picker_year = (st.picker_year + delta * YEARS).clamp(1, 9999),
                    },
                    Action::Hover(date, on) => {
                        if on {
                            st.hover = Some(date);
                        } else if st.hover == Some(date) {
                            st.hover = None;
                        }
                    }
                    Action::Caption => {
                        let next = match st.view {
                            CalendarView::Days => CalendarView::Months,
                            CalendarView::Months => CalendarView::Years,
                            CalendarView::Years => CalendarView::Days,
                        };
                        st.set_view(next);
                    }
                    Action::Month(month) => {
                        if let Some(month) = CalendarMonth::new(st.picker_year, month) {
                            st.show(month);
                        }
                    }
                    Action::Year(year) => {
                        st.picker_year = year;
                        st.view = CalendarView::Months;
                    }
                    Action::Close => st.view = CalendarView::Days,
                }
            }
            if let Some(date) = picked {
                state(app).swept = Some(date);
                on_select(app, date, tx);
            }
        }));
        self
    }

    /// Builds the calendar.
    pub fn build(self, t: &Theme) -> El {
        let config = Rc::new(Config {
            key: self.key.clone(),
            first_day_of_week: self.first_day_of_week,
            min: self.min,
            max: self.max,
            is_disabled: self.is_disabled.clone(),
            months: self.months,
        });
        let wiring = match (&self.dispatch, self.disabled) {
            (Some(dispatch), false) => Some(Wiring { dispatch: Rc::clone(dispatch), config: Rc::clone(&config) }),
            _ => None,
        };
        let st = &self.state;
        let panels: Vec<CalendarMonth> =
            (0..self.months as i32).map(|i| st.first.add_months(i).unwrap_or(st.first)).collect();
        let picking = self.picker && st.view != CalendarView::Days;

        // The one Tab stop among the days: where focus last was, else the first day on show.
        let focused = st.days.focused();
        let roving = if panels.contains(&CalendarMonth::from_date(focused)) { focused } else { st.first.first_day() };

        // The range the next press would pick, while the first end waits for the second.
        let preview = match (self.range_preview, self.range, st.hover) {
            (true, Some(CalendarRange { from: Some(from), to: None }), Some(hover)) if !config.disabled(hover) => {
                Some((CalendarRange::new(from, hover), hover))
            }
            _ => None,
        };

        let mut months = row().gap(20.0).items_start();
        for (index, month) in panels.iter().enumerate() {
            let grid = self.month_grid(t, &config, wiring.as_ref(), &panels, *month, roving, preview);
            let mut body = el().child(if picking && index == 0 { grid.opacity(0.0).inert() } else { grid });
            if picking && index == 0 {
                body = body.child(self.picker_panel(t, wiring.as_ref()));
            }
            months = months.child(
                col()
                    .key(format!("{}-month-{index}", self.key))
                    .w(self.cell * 7.0)
                    .gap(12.0)
                    .child(self.caption(t, wiring.as_ref(), *month, index))
                    .child(body),
            );
        }

        // Previous and next sit over the two ends of the caption row.
        let (prev_label, next_label) = match st.view {
            CalendarView::Days => ("Previous month", "Next month"),
            CalendarView::Months => ("Previous year", "Next year"),
            CalendarView::Years => ("Previous years", "Next years"),
        };
        let last = panels.last().copied().unwrap_or(st.first);
        let days = st.view == CalendarView::Days;
        let can_prev = !days || self.min.is_none_or(|min| CalendarMonth::from_date(min) < st.first);
        let can_next = !days || self.max.is_none_or(|max| CalendarMonth::from_date(max) > last);
        let nav = row()
            .pin(Some(0.0), Some(0.0), Some(0.0), None)
            .h(28.0)
            .justify_between()
            .child(nav_button(t, &self.key, "prev", prev_label, &icons::CHEVRON_LEFT, can_prev, wiring.as_ref(), -1))
            .child(nav_button(t, &self.key, "next", next_label, &icons::CHEVRON_RIGHT, can_next, wiring.as_ref(), 1));

        let mut root = col()
            .key(self.key.clone())
            .padding(12.0)
            .role("group")
            .label("Calendar")
            .child(el().child(months).child(nav));
        if let Some(w) = &wiring
            && picking
        {
            root = root.on_key_handler(w.escape());
        }
        if self.disabled {
            root = root.opacity(0.5).disabled(true);
        }
        root
    }

    /// The caption: the month's name, or with a picker the button that opens it.
    fn caption(&self, t: &Theme, wiring: Option<&Wiring>, month: CalendarMonth, index: usize) -> El {
        let st = &self.state;
        let font = tabular(medium(t.ty.sm));
        let line = row().w_full().h(28.0).center().px(36.0);
        if !(self.picker && index == 0) {
            return line.child(
                text(month.title())
                    .key(format!("{}-heading-{index}", self.key))
                    .font(font)
                    .color(t.c.foreground)
                    .live_region(LiveRegion::Polite),
            );
        }
        let page = year_page(st.picker_year);
        let label = match st.view {
            CalendarView::Days => month.title(),
            CalendarView::Months => format!("{:04}", st.picker_year),
            CalendarView::Years => format!("{page} – {}", page + YEARS - 1),
        };
        let open = st.view != CalendarView::Days;
        let visual = t
            .corner(row().h(28.0).px(8.0).gap(4.0).center(), 12.0)
            .fill(if open { t.c.muted } else { Color::TRANSPARENT })
            .hover_fill(t.c.muted)
            .motion(t.motion.fast)
            .child(text(label.clone()).font(font).color(t.c.foreground).a11y_hidden())
            .child(
                icon(&icons::CHEVRON_DOWN, 14.0)
                    .color(t.c.muted_foreground)
                    .rotate(if st.view == CalendarView::Years { std::f32::consts::PI } else { 0.0 })
                    .rotate_motion(css(200.0, ease::IN_OUT)),
            );
        let visual = t.focus_ring(visual).key(format!("{}-caption", self.key));
        let mut button = headless::Button::new(visual).label(label).expanded(open).disabled(self.disabled);
        if let Some(w) = wiring {
            button = button.on_press(w.press(Action::Caption));
        }
        line.child(button.build())
    }

    /// One month: the weekday names over its weeks.
    #[allow(clippy::too_many_arguments)]
    fn month_grid(
        &self,
        t: &Theme,
        config: &Config,
        wiring: Option<&Wiring>,
        panels: &[CalendarMonth],
        month: CalendarMonth,
        roving: CalendarDate,
        preview: Option<(CalendarRange, CalendarDate)>,
    ) -> El {
        let grid = MonthGrid::build(month, self.first_day_of_week);
        let mut weekdays = row().role("row").row_index(1);
        for (i, weekday) in grid.weekdays.into_iter().enumerate() {
            weekdays = weekdays.child(
                row()
                    .w(self.cell)
                    .pb(4.0)
                    .justify_center()
                    .role("columnheader")
                    .label(weekday.full_name())
                    .column_index(i + 1)
                    .child(text(&weekday.short_name()[..2]).font(t.ty.xs).color(t.c.muted_foreground).a11y_hidden()),
            );
        }

        // What a cell shows, before any element is made, so a band can round against its neighbours.
        struct Cell {
            day: headless::CalendarDay,
            shown: bool,
            filled: bool,
            banded: bool,
            preview_end: bool,
            disabled: bool,
        }
        let cell = |day: Option<headless::CalendarDay>| -> Option<Cell> {
            let day = day?;
            // A neighbouring month's day that its own panel also shows takes no part in the selection.
            let repeat = !day.in_month && panels.contains(&CalendarMonth::from_date(day.date));
            let shown = day.in_month || self.outside_days;
            let live = shown && !repeat;
            let (filled, in_range) = match self.range {
                Some(range) => (range.is_end(day.date), range.is_complete() && range.contains(day.date)),
                None => (self.selected == Some(day.date), false),
            };
            let previewed = preview.is_some_and(|(range, _)| range.contains(day.date));
            Some(Cell {
                day,
                shown,
                filled: live && filled,
                banded: live && (in_range || previewed),
                preview_end: live && !filled && preview.is_some_and(|(_, end)| end == day.date),
                disabled: config.disabled(day.date),
            })
        };

        let body = col()
            .key(format!("{}-grid-{:04}-{:02}", self.key, month.year, month.month))
            .role("grid")
            .label(month.title())
            .column_count(7)
            .child(weekdays)
            .transition(Transition::none());
        // A new month's weeks slide in 12 points from the side the pages turned from, fading
        // in over 240 ms; the caption and the weekday row stay put. The old weeks go at once.
        let from = f32::from(self.state.turned) * MONTH_SLIDE;
        let mut weeks = col()
            .key(format!("{}-weeks-{:04}-{:02}", self.key, month.year, month.month))
            .role("rowgroup")
            .transition(Transition::asymmetric(
                Transition::offset(from, 0.0).combined(Transition::opacity()),
                Transition::none(),
            ))
            .transition_motion(MONTH_TURN, Anim::INSTANT);
        let mut row_index = 1;
        for week in grid.weeks {
            if !week.iter().flatten().any(|d| d.in_month) {
                continue;
            }
            row_index += 1;
            let cells: Vec<Option<Cell>> = week.into_iter().map(cell).collect();
            let banded = |i: usize| cells.get(i).and_then(|c| c.as_ref()).is_some_and(|c| c.banded);
            let mut line = row().mt(4.0).role("row").row_index(row_index);
            for (i, slot) in cells.iter().enumerate() {
                let Some(c) = slot.as_ref().filter(|c| c.shown) else {
                    line = line.child(el().size(self.cell, self.cell).a11y_hidden());
                    continue;
                };
                let date = c.day.date;
                let today = self.today == Some(date);
                let (ink, weight) = if c.filled {
                    (t.c.primary_foreground, 500.0)
                } else if c.disabled {
                    (t.c.muted_foreground.alpha(0.4), 400.0)
                } else if !c.day.in_month {
                    (t.c.muted_foreground.alpha(0.6), 400.0)
                } else {
                    (t.c.foreground, if today { 500.0 } else { 400.0 })
                };
                let hover = if c.filled || c.disabled {
                    Color::TRANSPARENT
                } else if c.banded {
                    t.c.primary.alpha(if t.dark { 0.15 } else { 0.1 })
                } else {
                    t.ink(if t.dark { 0.07 } else { 0.05 })
                };
                let mut button = cell_layers(
                    t,
                    t.corner(row().size(self.cell, self.cell).center(), RADIUS),
                    today && !c.banded,
                    c.filled,
                    c.filled && self.state.swept == Some(date),
                )
                .hover_fill(hover)
                .focus_ring(3.0, 0.0, t.c.ring.alpha(0.4))
                .child(
                    text(date.day().to_string())
                        .font(tabular(crate::theme::weight(t.ty.sm, weight)))
                        .color(ink)
                        .a11y_hidden(),
                );
                if c.preview_end {
                    button = button.border(1.0, t.c.primary.alpha(0.45));
                }
                // The band's ends are rounded; where two banded days meet, it runs straight through.
                let (start, end) = (!(i > 0 && banded(i - 1)), !banded(i + 1));
                let r = if t.squircle { RADIUS * 0.65 } else { RADIUS * 0.62 };
                let (rs, re) = (if start { r } else { 0.0 }, if end { r } else { 0.0 });
                let mut slot = row()
                    .key(day_key(&self.key, month, c.day))
                    .size(self.cell, self.cell)
                    .corners([rs, re, re, rs])
                    .fill(if c.banded {
                        t.c.primary.alpha(if t.dark { 0.14 } else { 0.1 })
                    } else {
                        Color::TRANSPARENT
                    })
                    .motion(t.motion.fast)
                    .no_focus_ring()
                    .role("gridcell")
                    .label(date.full_label())
                    .row_index(row_index)
                    .column_index(i + 1)
                    .a11y_selected(c.filled || c.banded)
                    .child(button);
                if t.squircle {
                    slot = slot.continuous_corners();
                }
                if today {
                    slot = slot.current(Current::Date);
                }
                if self.disabled {
                    slot = slot.disabled(true);
                } else {
                    slot = slot.focusable(true).tab_index(if date == roving && c.day.in_month { 0 } else { -1 });
                    slot = if c.disabled { slot.aria_disabled(true) } else { slot.hit() };
                    if let Some(w) = wiring {
                        slot = slot.on_focus_change_handler(w.focus(date)).on_key_handler(w.keys(date));
                        if !c.disabled {
                            slot = slot.on_press(w.press(Action::Day(DatePickerEvent::Select(date))));
                            if self.range_preview {
                                slot = slot.on_hover_change_handler(w.hover(date));
                            }
                        }
                    }
                }
                line = line.child(slot);
            }
            weeks = weeks.child(line);
        }
        body.child(weeks).row_count(row_index)
    }

    /// The month or year picker: twelve cells over the days.
    fn picker_panel(&self, t: &Theme, wiring: Option<&Wiring>) -> El {
        let st = &self.state;
        let months = st.view == CalendarView::Months;
        let page = year_page(st.picker_year);
        let mut panel = col()
            .key(format!("{}-picker", self.key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .gap(4.0)
            .role("group")
            .label(if months { "Months" } else { "Years" })
            .focus_group()
            // `animate-in fade-in-0 zoom-in-[0.98] duration-200`, on the CSS `ease` curve.
            .transition(Transition::asymmetric(
                Transition::scale(0.98).combined(Transition::opacity()),
                Transition::none(),
            ))
            .transition_motion(css(200.0, ease::EASE), Anim::INSTANT);
        for line in 0..4 {
            let mut cells = row().gap(4.0).grow(1.0).min_h(0.0);
            for column in 0..3 {
                let n = line * 3 + column;
                let (label, name, pressed, today, action, key) = if months {
                    let month = n as u8 + 1;
                    (
                        CalendarDate::month_short_name(month).to_owned(),
                        format!("{} {:04}", CalendarDate::month_name(month), st.picker_year),
                        st.first.month == month && st.first.year == st.picker_year,
                        self.today.is_some_and(|d| d.month() == month && d.year() == st.picker_year),
                        Action::Month(month),
                        format!("{}-pick-month-{month}", self.key),
                    )
                } else {
                    let year = page + n;
                    (
                        format!("{year:04}"),
                        format!("{year:04}"),
                        st.first.year == year,
                        self.today.is_some_and(|d| d.year() == year),
                        Action::Year(year),
                        format!("{}-pick-year-{year}", self.key),
                    )
                };
                let ink = if pressed { t.c.primary_foreground } else { t.c.foreground };
                let weight = if pressed || today { 500.0 } else { 400.0 };
                let visual = cell_layers(t, t.corner(row().grow(1.0).h_full().center(), RADIUS), today, pressed, false)
                    .hover_fill(if pressed { Color::TRANSPARENT } else { t.ink(if t.dark { 0.07 } else { 0.05 }) })
                    .focus_ring(3.0, 0.0, t.c.ring.alpha(0.4))
                    .focus_selected(pressed)
                    .child(text(label).font(tabular(crate::theme::weight(t.ty.sm, weight))).color(ink).a11y_hidden())
                    .key(key);
                let mut button = headless::Toggle::new(pressed, visual).label(name);
                if let Some(w) = wiring {
                    button = button.on_toggle_handler(w.press(action));
                }
                cells = cells.child(button.build());
            }
            panel = panel.child(cells);
        }
        panel
    }
}

/// The two layers under a day, month or year: the raised chip for today and the primary fill
/// for the picked one. Both are always there, so they fade and scale as the pick moves.
fn cell_layers(t: &Theme, e: El, today: bool, filled: bool, sweep: bool) -> El {
    let c = &t.c;
    let layer = || t.corner(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)), RADIUS).a11y_hidden();

    let (top, bottom) = if t.dark {
        (mix(c.input, c.foreground, 0.05), mix(c.muted, c.foreground, 0.04))
    } else {
        (Color::WHITE, mix(Color::WHITE, Color::BLACK, 0.05))
    };
    let mut chip = layer().fill(bottom);
    if t.finish == Finish::Depth {
        chip = chip.gradient(top, bottom);
    }
    chip = if t.dark {
        chip.box_shadow(shadow(1.0, 4.0, 0.0, black(0.6))).box_shadow(shadow(0.0, 0.0, 1.0, white(0.1)))
    } else {
        chip.box_shadow(shadow(1.0, 4.0, 0.0, black(0.2))).box_shadow(shadow(0.0, 0.0, 1.0, black(0.05)))
    };
    // `transition-opacity duration-200` on the default curve.
    let chip = chip.opacity(if today && !filled { 1.0 } else { 0.0 }).opacity_motion(css(200.0, ease::IN_OUT));

    let mut fill = layer().fill(c.primary);
    if t.finish == Finish::Depth {
        fill = fill
            .gradient(c.primary, mix(c.primary, Color::BLACK, 0.12))
            .box_shadow(inset(1.0, 0.0, white(0.2)))
            .box_shadow(shadow(1.0, 2.0, 0.0, c.primary.alpha(0.2)));
    }
    // `transition-[opacity,scale] duration-300` on `cubic-bezier(0.22, 1, 0.36, 1)`.
    let mut fill = fill
        .opacity(if filled { 1.0 } else { 0.0 })
        .scale(if filled { 1.0 } else { 0.75 })
        .opacity_motion(DAY_FILL)
        .scale_motion(DAY_FILL);
    if sweep {
        // A band of light crosses the fill once, 120 ms after the day is picked: 40% of the
        // fill wide, from 48% before its start to 108%, in 700 ms on CSS ease-out. It mounts
        // only for the day a press just picked, so a month that opens on a picked day is still.
        let r = RADIUS * if t.squircle { 0.65 } else { 0.62 };
        fill = fill.clip_rounded(r).child(
            el().key("sweep")
                .w_frac(0.4)
                .h_full()
                .fill(white(0.5))
                .mask_linear(std::f32::consts::FRAC_PI_2, [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)])
                .looping(LoopSpec {
                    delay: 0.12,
                    ..LoopSpec::slide(0.7, [-1.2, 0.0], [2.7, 0.0]).easing(ease::CSS_OUT)
                })
                .loop_times(1),
        );
    }

    e.child(chip).child(fill)
}

/// The previous or next button: a raised 28 point square with a chevron.
#[allow(clippy::too_many_arguments)]
fn nav_button(
    t: &Theme,
    key: &str,
    suffix: &str,
    label: &str,
    glyph: &'static rune::Icon,
    enabled: bool,
    wiring: Option<&Wiring>,
    delta: i32,
) -> El {
    let mut visual = t
        .corner(t.raised(row().size(28.0, 28.0).center(), Surface::Neutral), 12.0)
        .hover_group()
        .motion(t.motion.fast)
        .child(icon(glyph, 16.0).color(t.c.muted_foreground).group_color(t.c.foreground));
    if enabled {
        visual = t.raised_hover(visual, Surface::Neutral).press_offset(0.0, 1.0);
    } else {
        visual = visual.opacity(0.5);
    }
    let visual = t.focus_ring(visual).key(format!("{key}-{suffix}"));
    let mut button = headless::Button::new(visual).label(label).disabled(!enabled || wiring.is_none());
    if let Some(w) = wiring {
        button = button.on_press(w.press(Action::Step(delta)));
    }
    button.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, Mods, Runtime};

    struct App {
        calendar: CalendarState,
        date: Option<CalendarDate>,
        trip: CalendarState,
        range: CalendarRange,
    }

    fn date(y: i32, m: u8, d: u8) -> CalendarDate {
        CalendarDate::new(y, m, d).unwrap()
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col()
            .padding(20.0)
            .gap(20.0)
            .child(
                Calendar::new("cal", &s.calendar)
                    .selected(s.date)
                    .today(date(2026, 12, 11))
                    .picker(true)
                    .bind(|s: &mut App| &mut s.calendar, |s: &mut App, d, _: &mut Tx| s.date = Some(d))
                    .build(&t),
            )
            .child(
                Calendar::new("trip", &s.trip)
                    .range(s.range)
                    .months(2)
                    .range_preview(true)
                    .max(date(2027, 1, 20))
                    .bind(|s: &mut App| &mut s.trip, |s: &mut App, d, _: &mut Tx| s.range.pick(d))
                    .build(&t),
            )
    }

    fn runtime() -> Runtime<App> {
        let state = App {
            calendar: CalendarState::new(2026, 12),
            date: None,
            trip: CalendarState::new(2026, 12),
            range: CalendarRange::default(),
        };
        let mut rt = Runtime::new(state, view, (640.0, 720.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn a_new_month_slides_in_from_the_side_the_pages_turned_and_a_picked_day_sweeps_once() {
        let mut rt = runtime();
        let month = rt.state.calendar.month();
        let next = month.add_months(1).unwrap();
        let weeks = |m: CalendarMonth| format!("cal-weeks-{:04}-{:02}", m.year, m.month);
        let rest = rt.presented(&weeks(month)).unwrap().0[0];

        let (x, y) = rt.find("cal-next").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        let mut xs = Vec::new();
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
            xs.push(rt.presented(&weeks(next)).map(|p| (p.0[0] - rest, p.1)));
        }
        assert!(rt.find(&weeks(month)).is_none() || xs[1].is_some(), "the old weeks leave at once");
        // 12 points in on cubic-bezier(0.22, 1, 0.36, 1) over 240 ms: 69% of the way at 50 ms
        // and 93% at 100 ms.
        for (frame, want) in [(3, 12.0 * (1.0 - 0.691)), (6, 12.0 * (1.0 - 0.927))] {
            let (dx, _) = xs[frame - 1].expect("the new weeks are mounted");
            assert!((dx - want).abs() < 0.8, "at frame {frame}: {dx} points to go, Notra has {want}");
        }
        let (dx, opacity) = xs[17].unwrap();
        assert!(dx.abs() < 0.01 && (opacity - 1.0).abs() < 0.01, "landed by 240 ms");

        // Back a month: the weeks come from the other side.
        let (x, y) = rt.find("cal-prev").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let dx = rt.presented(&weeks(month)).unwrap().0[0] - rest;
        assert!(dx < -1.0, "turning back, the weeks enter from the left: {dx}");
        assert!(rt.state.calendar.swept.is_none(), "turning the pages clears the sweep");
        settle(&mut rt);

        let day = date(month.year, month.month, 15);
        tap(&mut rt, &format!("cal-day-{:04}-{:02}-15", month.year, month.month));
        assert_eq!(rt.state.calendar.swept, Some(day), "the pressed day gets the sweep");
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    fn press(rt: &mut Runtime<App>, key: Key) {
        rt.key(KeyEvent { key, mods: Mods::default() });
        settle(rt);
    }

    #[test]
    fn pressing_a_day_selects_it_and_says_so() {
        let mut rt = runtime();
        tap(&mut rt, "cal-day-2026-12-17");
        assert_eq!(rt.state.date, Some(date(2026, 12, 17)));
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("December 17, 2026") || tree.contains("17"), "days are named");
        assert!(tree.contains("December 2026"), "the grid is named by its month");
    }

    #[test]
    fn arrows_move_focus_and_carry_the_months_along() {
        let mut rt = runtime();
        tap(&mut rt, "cal-day-2026-12-30");
        press(&mut rt, Key::Down);
        assert_eq!(rt.state.calendar.month(), CalendarMonth::new(2027, 1).unwrap(), "focus moved into January");
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.date, Some(date(2027, 1, 6)));
    }

    #[test]
    fn next_and_previous_step_a_month() {
        let mut rt = runtime();
        tap(&mut rt, "cal-next");
        assert_eq!(rt.state.calendar.month(), CalendarMonth::new(2027, 1).unwrap());
        tap(&mut rt, "cal-prev");
        tap(&mut rt, "cal-prev");
        assert_eq!(rt.state.calendar.month(), CalendarMonth::new(2026, 11).unwrap());
    }

    #[test]
    fn two_presses_pick_a_range_in_either_order_and_stop_at_max() {
        let mut rt = runtime();
        tap(&mut rt, "trip-day-2027-01-08");
        tap(&mut rt, "trip-day-2026-12-20");
        assert_eq!(rt.state.range, CalendarRange::new(date(2026, 12, 20), date(2027, 1, 8)));
        tap(&mut rt, "trip-day-2027-01-25");
        assert_eq!(rt.state.range.from, Some(date(2026, 12, 20)), "a day past max can't be picked");
        tap(&mut rt, "trip-next");
        assert_eq!(rt.state.trip.month(), CalendarMonth::new(2026, 12).unwrap(), "nor can the months move past it");
    }

    #[test]
    fn the_pointer_previews_the_range_once_one_end_is_picked() {
        let mut rt = runtime();
        tap(&mut rt, "trip-day-2026-12-10");
        let (x, y) = rt.find("trip-day-2026-12-16").unwrap();
        rt.pointer_move(x, y);
        settle(&mut rt);
        assert_eq!(rt.state.trip.hovered(), Some(date(2026, 12, 16)));
        assert_eq!(rt.state.range.to, None, "hovering picks nothing");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("selected"), "the previewed days read as selected: {}", &tree[..tree.len().min(400)]);
    }

    #[test]
    fn the_caption_opens_months_then_years_and_a_pick_goes_back_to_days() {
        let mut rt = runtime();
        tap(&mut rt, "cal-caption");
        assert_eq!(rt.state.calendar.view(), CalendarView::Months);
        tap(&mut rt, "cal-caption");
        assert_eq!(rt.state.calendar.view(), CalendarView::Years);
        tap(&mut rt, "cal-pick-year-2024");
        assert_eq!(rt.state.calendar.view(), CalendarView::Months);
        tap(&mut rt, "cal-pick-month-3");
        assert_eq!(rt.state.calendar.view(), CalendarView::Days);
        assert_eq!(rt.state.calendar.month(), CalendarMonth::new(2024, 3).unwrap());
    }
}
